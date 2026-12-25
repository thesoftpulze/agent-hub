use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::{Notify, broadcast, oneshot};

use crate::lock::AgentLock;
use crate::manager::Tools;
use crate::runtime::{self, Event, EventStream, InfoFuture, Runtime, RuntimeInfo};
use crate::store::{Answer, Ask, Content, Entry, Store};
use crate::tool_server::ToolServer;
use crate::{Agent, Error, Registry, Result, RuntimeKind};

type RuntimeFactory = fn(RuntimeKind) -> Box<dyn Runtime>;

/// Runs agents in parallel. Each agent handles its own messages one at a time, in order.
#[derive(Clone)]
pub struct Supervisor {
    shared: Arc<Shared>,
}

struct Shared {
    registry: Registry,
    store: Store,
    runtimes: RuntimeFactory,
    workers: Mutex<HashMap<String, Worker>>,
    /// Questions waiting for the user, by the id of their entry.
    questions: Mutex<HashMap<i64, Question>>,
    updates: broadcast::Sender<Update>,
}

#[derive(Default)]
struct Worker {
    status: Status,
    queue: VecDeque<Job>,
    /// Interrupts the current turn. Present while a task is working through the queue.
    current: Option<Arc<Notify>>,
}

struct Job {
    turn: i64,
    message: String,
    cancel: Arc<Notify>,
}

struct Question {
    agent: String,
    turn: i64,
    answer: oneshot::Sender<bool>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Busy,
    /// The last turn failed. The agent still accepts messages.
    Error,
    /// Refuses messages until started again.
    Stopped,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Update {
    Entry(Entry),
    Status {
        agent: String,
        status: Status,
    },
    TurnEnded {
        agent: String,
        turn: i64,
    },
    /// Part of a reply while it is being written. It is not saved; the reply's own entry
    /// replaces it.
    Delta {
        agent: String,
        turn: i64,
        text: String,
        /// Whether the reply starts here. Someone who missed its start can't show the rest.
        first: bool,
    },
    /// The main agent created, changed or deleted an agent.
    AgentsChanged,
}

impl Supervisor {
    pub fn new(registry: Registry, store: Store) -> Self {
        Self::with_runtimes(registry, store, runtime::for_kind)
    }

    pub fn with_runtimes(registry: Registry, store: Store, runtimes: RuntimeFactory) -> Self {
        Self {
            shared: Arc::new(Shared {
                registry,
                store,
                runtimes,
                workers: Mutex::default(),
                questions: Mutex::default(),
                updates: broadcast::channel(1024).0,
            }),
        }
    }

    pub fn registry(&self) -> &Registry {
        &self.shared.registry
    }

    /// What each runtime offers, or why it can't be used.
    pub async fn runtimes(&self) -> Vec<(RuntimeKind, Result<RuntimeInfo>)> {
        let checks = RuntimeKind::ALL.map(|kind| (kind, tokio::spawn(self.load_info(kind))));
        let mut runtimes = Vec::new();
        for (kind, check) in checks {
            let info = check
                .await
                .unwrap_or_else(|error| Err(Error::Runtime(error.to_string())));
            runtimes.push((kind, info));
        }
        runtimes
    }

    pub(crate) async fn runtime_info(&self, kind: RuntimeKind) -> Result<RuntimeInfo> {
        self.load_info(kind).await
    }

    fn load_info(&self, kind: RuntimeKind) -> InfoFuture {
        (self.shared.runtimes)(kind).info(self.registry().home())
    }

    pub fn store(&self) -> &Store {
        &self.shared.store
    }

    /// Everything that happens from now on, for all agents.
    pub fn subscribe(&self) -> broadcast::Receiver<Update> {
        self.shared.updates.subscribe()
    }

    pub fn status(&self, agent: &str) -> Status {
        self.shared
            .workers()
            .get(agent)
            .map_or(Status::Idle, |worker| worker.status)
    }

    /// Queues a message and returns the id of its turn. Must be called inside a Tokio
    /// runtime. The turn runs to its end whether or not anyone is subscribed.
    pub fn send(&self, agent: &str, message: &str) -> Result<i64> {
        self.start_turn(agent, message, Content::User(message.to_owned()))
    }

    pub(crate) fn send_from_main(&self, agent: &str, message: &str) -> Result<i64> {
        self.start_turn(agent, message, Content::Main(message.to_owned()))
    }

    fn start_turn(&self, agent: &str, message: &str, content: Content) -> Result<i64> {
        self.shared.registry.get(agent)?;
        let mut workers = self.shared.workers();
        let worker = workers.entry(agent.to_owned()).or_default();
        if worker.status == Status::Stopped {
            return Err(Error::AgentStopped(agent.to_owned()));
        }
        let entry = self.shared.store.start_turn(agent, &content)?;
        let turn = entry.turn;
        self.shared.publish(Update::Entry(entry));
        let job = Job {
            turn,
            message: message.to_owned(),
            cancel: Arc::default(),
        };
        if worker.current.is_some() {
            worker.queue.push_back(job);
        } else {
            self.shared.begin(agent, worker, &job);
            tokio::spawn(work(self.shared.clone(), agent.to_owned(), job));
        }
        Ok(turn)
    }

    /// Stops the current turn. Queued messages still run.
    pub fn cancel(&self, agent: &str) {
        if let Some(worker) = self.shared.workers().get(agent)
            && let Some(current) = &worker.current
        {
            current.notify_one();
        }
    }

    /// Stops the current turn, drops queued messages and refuses new ones.
    pub fn stop(&self, agent: &str) -> Result<()> {
        self.shared.registry.get(agent)?;
        self.shared.halt(agent)
    }

    /// Makes a stopped agent accept messages again.
    pub fn start(&self, agent: &str) {
        if let Some(worker) = self.shared.workers().get_mut(agent)
            && worker.status == Status::Stopped
        {
            let status = match worker.current {
                Some(_) => Status::Busy,
                None => Status::Idle,
            };
            self.shared.set_status(agent, worker, status);
        }
    }

    /// Answers a question from the main agent. `ask` is the id of its [`Content::Ask`] entry.
    pub fn answer(&self, ask: i64, approved: bool) -> Result<()> {
        let question = self.shared.questions().remove(&ask);
        let Question {
            agent,
            turn,
            answer,
        } = question.ok_or(Error::NotWaiting)?;
        let content = Content::Answer(Answer { ask, approved });
        self.shared.record(&agent, turn, content)?;
        let _ = answer.send(approved);
        Ok(())
    }

    /// Waits for the user's answer. Stopping the turn withdraws the question.
    pub(crate) async fn confirm(&self, agent: &str, turn: i64, ask: Ask) -> Result<bool> {
        let (answer, answered) = oneshot::channel();
        let entry = self.shared.store.add(agent, turn, &Content::Ask(ask))?;
        let _withdraw = Withdraw(&self.shared, entry.id);
        self.shared.questions().insert(
            entry.id,
            Question {
                agent: agent.to_owned(),
                turn,
                answer,
            },
        );
        self.shared.publish(Update::Entry(entry));
        Ok(answered.await.unwrap_or(false))
    }

    pub(crate) fn record_action(&self, agent: &str, turn: i64, text: String) -> Result<()> {
        self.shared.record(agent, turn, Content::Action(text))?;
        self.shared.publish(Update::AgentsChanged);
        Ok(())
    }

    /// Makes the next message start a conversation without the earlier context.
    pub fn new_session(&self, agent: &str) -> Result<()> {
        self.shared.registry.get(agent)?;
        self.shared.store.clear_sessions(agent)
    }

    /// Stops the agent, then deletes its files and history.
    pub async fn delete(&self, agent: &str) -> Result<()> {
        self.shared.registry.check_exists(agent)?;
        self.shared.halt(agent)?;
        let _lock = AgentLock::acquire(self.shared.registry.home(), agent).await?;
        self.shared.registry.delete(agent)?;
        self.shared.store.delete_agent(agent)?;
        self.shared.workers().remove(agent);
        Ok(())
    }
}

struct Withdraw<'a>(&'a Shared, i64);

impl Drop for Withdraw<'_> {
    fn drop(&mut self) {
        self.0.questions().remove(&self.1);
    }
}

impl Shared {
    fn questions(&self) -> MutexGuard<'_, HashMap<i64, Question>> {
        self.questions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn workers(&self) -> MutexGuard<'_, HashMap<String, Worker>> {
        self.workers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn publish(&self, update: Update) {
        let _ = self.updates.send(update);
    }

    fn set_status(&self, agent: &str, worker: &mut Worker, status: Status) {
        if worker.status != status {
            worker.status = status;
            self.publish(Update::Status {
                agent: agent.to_owned(),
                status,
            });
        }
    }

    fn record(&self, agent: &str, turn: i64, content: Content) -> Result<()> {
        let entry = self.store.add(agent, turn, &content)?;
        self.publish(Update::Entry(entry));
        Ok(())
    }

    fn end_turn(&self, agent: &str, turn: i64) {
        self.publish(Update::TurnEnded {
            agent: agent.to_owned(),
            turn,
        });
    }

    fn halt(&self, agent: &str) -> Result<()> {
        let dropped = {
            let mut workers = self.workers();
            let worker = workers.entry(agent.to_owned()).or_default();
            self.set_status(agent, worker, Status::Stopped);
            if let Some(current) = &worker.current {
                current.notify_one();
            }
            std::mem::take(&mut worker.queue)
        };
        for job in dropped {
            self.record(agent, job.turn, Content::Stopped)?;
            self.end_turn(agent, job.turn);
        }
        Ok(())
    }

    fn begin(&self, agent: &str, worker: &mut Worker, job: &Job) {
        worker.current = Some(job.cancel.clone());
        self.set_status(agent, worker, Status::Busy);
    }

    /// Takes the next job, or settles on `status` if there is none.
    fn next_job(&self, agent: &str, status: Status) -> Option<Job> {
        let mut workers = self.workers();
        let worker = workers.get_mut(agent)?;
        let job = worker.queue.pop_front();
        match &job {
            Some(job) => self.begin(agent, worker, job),
            None => {
                worker.current = None;
                if worker.status != Status::Stopped {
                    self.set_status(agent, worker, status);
                }
            }
        }
        job
    }

    /// A turn has no ending if the process running it was killed.
    fn close_abandoned_turns(&self, agent: &str, before: i64) -> Result<()> {
        for turn in self.store.unfinished_turns(agent, before)? {
            self.record(agent, turn, Content::Stopped)?;
        }
        Ok(())
    }

    async fn run_turn(self: &Arc<Self>, agent: &str, job: &Job) -> Result<()> {
        let _lock = tokio::select! {
            () = job.cancel.notified() => return self.record(agent, job.turn, Content::Stopped),
            lock = AgentLock::acquire(self.registry.home(), agent) => lock?,
        };
        let agent = self.registry.get(agent)?;
        self.close_abandoned_turns(&agent.name, job.turn)?;
        self.registry.sync(&agent)?;

        let session = self.store.session(&agent.name, agent.runtime)?;
        let tools = agent.is_main().then(ToolServer::open).transpose()?;
        let mut events = (self.runtimes)(agent.runtime).send(
            self.registry.home(),
            &agent,
            &job.message,
            session.as_deref(),
            tools.as_ref().map(ToolServer::socket),
        )?;
        let result = tokio::select! {
            () = job.cancel.notified() => self.record(&agent.name, job.turn, Content::Stopped),
            result = self.record_events(&agent, job.turn, &mut events) => result,
            result = self.serve(tools.as_ref(), job.turn) => result,
        };
        // Keeps the lock until the runtime has stopped.
        events.close();
        while events.recv().await.is_some() {}
        result
    }

    async fn serve(self: &Arc<Self>, server: Option<&ToolServer>, turn: i64) -> Result<()> {
        let Some(server) = server else {
            return std::future::pending().await;
        };
        let supervisor = Supervisor {
            shared: self.clone(),
        };
        server.serve(Tools::new(supervisor, turn)).await
    }

    async fn record_events(
        &self,
        agent: &Agent,
        turn: i64,
        events: &mut EventStream,
    ) -> Result<()> {
        let mut writing = false;
        while let Some(event) = events.recv().await {
            let content = match event {
                Event::Session(session) => {
                    self.store
                        .set_session(&agent.name, agent.runtime, &session)?;
                    continue;
                }
                Event::TextDelta(text) => {
                    self.publish(Update::Delta {
                        agent: agent.name.clone(),
                        turn,
                        text,
                        first: !std::mem::replace(&mut writing, true),
                    });
                    continue;
                }
                Event::Text(text) => {
                    writing = false;
                    Content::Agent(text)
                }
                Event::ToolCall(call) => Content::Tool(call),
                Event::Done => return self.record(&agent.name, turn, Content::Done),
                Event::Error(message) => return Err(Error::Turn(message)),
            };
            self.record(&agent.name, turn, content)?;
        }
        Err(Error::Turn("the runtime stopped without finishing".into()))
    }
}

async fn work(shared: Arc<Shared>, agent: String, first: Job) {
    let mut next = Some(first);
    while let Some(job) = next {
        let status = match shared.run_turn(&agent, &job).await {
            Ok(()) => Status::Idle,
            Err(error) => {
                let _ = shared.record(&agent, job.turn, Content::Error(error.to_string()));
                Status::Error
            }
        };
        shared.end_turn(&agent, job.turn);
        next = shared.next_job(&agent, status);
    }
}
