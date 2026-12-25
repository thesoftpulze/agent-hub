use std::time::Duration;

use agent_core::runtime::{ClaudeCode, OpenCode, Runtime};
use agent_core::store::{Content, Entry};
use agent_core::supervisor::{Status, Update};
use agent_core::{Agent, Color, Error, Home, Registry, RuntimeKind, Store, Supervisor};
use tempfile::TempDir;
use tokio::sync::broadcast::Receiver;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake-opencode");
const FAKE_CLAUDE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake-claude");

fn fake_runtime(kind: RuntimeKind) -> Box<dyn Runtime> {
    match kind {
        RuntimeKind::OpenCode => Box::new(OpenCode::new(FAKE)),
        RuntimeKind::ClaudeCode => Box::new(ClaudeCode::new(FAKE_CLAUDE)),
    }
}

struct Hub {
    root: TempDir,
}

impl Hub {
    fn new(agents: &[&str]) -> Self {
        let hub = Self {
            root: tempfile::tempdir().unwrap(),
        };
        for name in agents {
            hub.create(name);
        }
        hub
    }

    fn registry(&self) -> Registry {
        Registry::new(Home::new(self.root.path()).unwrap())
    }

    fn create(&self, name: &str) {
        self.registry()
            .create(&Agent {
                name: name.to_owned(),
                role: "Dev".into(),
                color: Color::Sky,
                runtime: RuntimeKind::OpenCode,
                provider: "opencode-go".into(),
                model: "glm".into(),
                workspace: None,
                skills: [].into(),
                mcp: [].into(),
            })
            .unwrap();
    }

    /// Each call acts like a fresh start of the program on the same data.
    fn supervisor(&self) -> Supervisor {
        let registry = self.registry();
        let store = Store::open(registry.home()).unwrap();
        Supervisor::with_runtimes(registry, store, fake_runtime)
    }
}

async fn next(updates: &mut Receiver<Update>) -> Update {
    tokio::time::timeout(Duration::from_secs(10), updates.recv())
        .await
        .expect("timed out")
        .unwrap()
}

async fn wait_for_end(updates: &mut Receiver<Update>, expected: i64) {
    while !matches!(next(updates).await, Update::TurnEnded { turn, .. } if turn == expected) {}
}

async fn wait_for_status(updates: &mut Receiver<Update>, expected: Status) {
    while !matches!(next(updates).await, Update::Status { status, .. } if status == expected) {}
}

async fn run(supervisor: &Supervisor, agent: &str, message: &str) -> Vec<Content> {
    let mut updates = supervisor.subscribe();
    let turn = supervisor.send(agent, message).unwrap();
    wait_for_end(&mut updates, turn).await;
    turn_contents(&supervisor.store().history(agent, 100).unwrap(), turn)
}

fn turn_contents(entries: &[Entry], turn: i64) -> Vec<Content> {
    entries
        .iter()
        .filter(|entry| entry.turn == turn)
        .map(|entry| entry.content.clone())
        .collect()
}

fn reply(contents: &[Content]) -> &str {
    match contents {
        [.., Content::Agent(text), Content::Done] => text,
        other => panic!("expected a reply, got {other:?}"),
    }
}

#[tokio::test]
async fn agents_work_at_the_same_time() {
    let hub = Hub::new(&["sam", "ria"]);
    let supervisor = hub.supervisor();
    let mut updates = supervisor.subscribe();
    let sam = supervisor.send("sam", "meet ria").unwrap();
    let ria = supervisor.send("ria", "meet sam").unwrap();

    let mut ended = Vec::new();
    while ended.len() < 2 {
        if let Update::TurnEnded { turn, .. } = next(&mut updates).await {
            ended.push(turn);
        }
    }
    ended.sort();
    assert_eq!(ended, [sam, ria]);
    assert_eq!(supervisor.store().history("sam", 100).unwrap().len(), 4);
}

#[tokio::test]
async fn one_agent_answers_in_order() {
    let hub = Hub::new(&["sam"]);
    let supervisor = hub.supervisor();
    let mut updates = supervisor.subscribe();
    let first = supervisor.send("sam", "one").unwrap();
    let second = supervisor.send("sam", "two").unwrap();
    assert_eq!(supervisor.status("sam"), Status::Busy);
    wait_for_end(&mut updates, first).await;
    wait_for_end(&mut updates, second).await;
    wait_for_status(&mut updates, Status::Idle).await;

    let history = supervisor.store().history("sam", 100).unwrap();
    let turns: Vec<_> = history.iter().map(|entry| entry.turn).collect();
    assert_eq!(
        turns,
        [first, first, first, first, second, second, second, second]
    );
    assert!(reply(&turn_contents(&history, first)).starts_with("one|"));
    assert!(reply(&turn_contents(&history, second)).starts_with("two|"));
}

#[tokio::test]
async fn context_and_history_survive_a_restart() {
    let hub = Hub::new(&["sam"]);
    let first = run(&hub.supervisor(), "sam", "hello").await;
    assert!(!reply(&first).contains("--session"));

    let supervisor = hub.supervisor();
    assert_eq!(supervisor.store().history("sam", 100).unwrap().len(), 4);
    let second = run(&supervisor, "sam", "again").await;
    assert!(reply(&second).contains("--session ses_1"));

    supervisor.new_session("sam").unwrap();
    let third = run(&supervisor, "sam", "fresh").await;
    assert!(!reply(&third).contains("--session"));
}

#[test]
fn a_turn_cut_off_by_a_crash_is_closed_by_the_next_one() {
    let start = || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    };
    let hub = Hub::new(&["sam"]);
    let crashed = start();
    let cut_off = crashed.block_on(async { hub.supervisor().send("sam", "hang").unwrap() });
    drop(crashed);

    let supervisor = hub.supervisor();
    reply(&start().block_on(run(&supervisor, "sam", "hi")));
    assert_eq!(
        turn_contents(&supervisor.store().history("sam", 100).unwrap(), cut_off),
        [Content::User("hang".into()), Content::Stopped]
    );
}

#[tokio::test]
async fn a_failed_turn_is_recorded_and_the_agent_recovers() {
    let hub = Hub::new(&["sam"]);
    let supervisor = hub.supervisor();
    let mut updates = supervisor.subscribe();
    let contents = run(&supervisor, "sam", "bad-model").await;
    assert_eq!(
        contents,
        [
            Content::User("bad-model".into()),
            Content::Error("Model unavailable".into()),
        ]
    );
    wait_for_status(&mut updates, Status::Error).await;

    reply(&run(&supervisor, "sam", "hi").await);
    wait_for_status(&mut updates, Status::Idle).await;
}

#[tokio::test]
async fn cancel_stops_only_the_current_turn() {
    let hub = Hub::new(&["sam"]);
    let supervisor = hub.supervisor();
    let mut updates = supervisor.subscribe();
    let hanging = supervisor.send("sam", "hang").unwrap();
    let queued = supervisor.send("sam", "next").unwrap();
    supervisor.cancel("sam").unwrap();
    wait_for_end(&mut updates, hanging).await;
    wait_for_end(&mut updates, queued).await;

    let history = supervisor.store().history("sam", 100).unwrap();
    assert_eq!(
        turn_contents(&history, hanging),
        [Content::User("hang".into()), Content::Stopped]
    );
    reply(&turn_contents(&history, queued));
}

#[tokio::test]
async fn a_stopped_agent_drops_its_queue_until_started_again() {
    let hub = Hub::new(&["sam"]);
    let supervisor = hub.supervisor();
    let mut updates = supervisor.subscribe();
    let hanging = supervisor.send("sam", "hang").unwrap();
    let queued = supervisor.send("sam", "next").unwrap();
    supervisor.stop("sam").unwrap();
    wait_for_end(&mut updates, queued).await;
    wait_for_end(&mut updates, hanging).await;

    let history = supervisor.store().history("sam", 100).unwrap();
    for turn in [hanging, queued] {
        assert_eq!(
            turn_contents(&history, turn).last(),
            Some(&Content::Stopped)
        );
    }
    assert_eq!(supervisor.status("sam"), Status::Stopped);
    assert!(matches!(
        supervisor.send("sam", "hi"),
        Err(Error::AgentStopped(_))
    ));

    supervisor.start("sam");
    reply(&run(&supervisor, "sam", "hi").await);
}

#[tokio::test]
async fn separate_processes_take_turns_on_one_agent() {
    let hub = Hub::new(&["sam"]);
    let (first, second) = (hub.supervisor(), hub.supervisor());
    let mut first_updates = first.subscribe();
    let hanging = first.send("sam", "hang").unwrap();
    let pid = hub.root.path().join("agents/sam/workspace/pid");
    while !pid.exists() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let mut second_updates = second.subscribe();
    let waiting = second.send("sam", "hi").unwrap();
    let ended = wait_for_end(&mut second_updates, waiting);
    assert!(
        tokio::time::timeout(Duration::from_millis(300), ended)
            .await
            .is_err()
    );

    first.cancel("sam").unwrap();
    wait_for_end(&mut first_updates, hanging).await;
    wait_for_end(&mut second_updates, waiting).await;
}

#[tokio::test]
async fn delete_stops_the_agent_and_forgets_it() {
    let hub = Hub::new(&["sam"]);
    let supervisor = hub.supervisor();
    run(&supervisor, "sam", "hello").await;
    supervisor.send("sam", "hang").unwrap();
    supervisor.delete("sam").await.unwrap();

    assert!(matches!(
        supervisor.send("sam", "hi"),
        Err(Error::AgentNotFound(_))
    ));
    hub.create("sam");
    assert_eq!(supervisor.store().history("sam", 100).unwrap(), []);
    let contents = run(&supervisor, "sam", "hello").await;
    assert!(!reply(&contents).contains("--session"));
}

#[tokio::test]
async fn pieces_of_a_reply_are_shown_live_but_only_the_reply_is_saved() {
    let hub = Hub::new(&[]);
    hub.registry()
        .create(&Agent {
            name: "cleo".into(),
            role: "Dev".into(),
            color: Color::Sky,
            runtime: RuntimeKind::ClaudeCode,
            provider: "claude".into(),
            model: "haiku".into(),
            workspace: None,
            skills: [].into(),
            mcp: [].into(),
        })
        .unwrap();
    let supervisor = hub.supervisor();
    let mut updates = supervisor.subscribe();
    let turn = supervisor.send("cleo", "stream").unwrap();

    let mut pieces = Vec::new();
    loop {
        match next(&mut updates).await {
            Update::Delta {
                agent,
                turn: of,
                text,
                first,
            } => {
                assert_eq!((agent.as_str(), of), ("cleo", turn));
                pieces.push((text, first));
            }
            Update::TurnEnded { turn: ended, .. } if ended == turn => break,
            _ => {}
        }
    }
    assert_eq!(pieces, [("Hel".into(), true), ("lo".into(), false)]);
    let saved = turn_contents(&supervisor.store().history("cleo", 100).unwrap(), turn);
    assert_eq!(
        saved,
        [
            Content::User("stream".into()),
            Content::Agent("Hello".into()),
            Content::Done
        ]
    );
}

const WATCH: Duration = Duration::from_millis(20);

#[tokio::test]
async fn the_hub_shows_turns_that_another_process_ran() {
    let hub = Hub::new(&["sam"]);
    let watcher = hub.supervisor();
    watcher.watch_other_processes(WATCH);
    let mut updates = watcher.subscribe();

    let other = hub.supervisor();
    let contents = run(&other, "sam", "hello").await;
    assert!(contents.contains(&Content::Done), "{contents:?}");

    let mut seen = Vec::new();
    while !seen.contains(&Content::Done) {
        if let Update::Entry(entry) = next(&mut updates).await {
            assert_eq!(entry.agent, "sam");
            seen.push(entry.content);
        }
    }
    assert_eq!(seen.first(), Some(&Content::User("hello".into())));
}

#[tokio::test]
async fn an_agent_busy_in_another_process_shows_as_busy_until_it_stops() {
    let hub = Hub::new(&["sam"]);
    let watcher = hub.supervisor();
    watcher.watch_other_processes(WATCH);
    let mut updates = watcher.subscribe();

    let other = hub.supervisor();
    other.send("sam", "hang").unwrap();
    wait_for_status(&mut updates, Status::Elsewhere).await;
    assert_eq!(watcher.status("sam"), Status::Elsewhere);
    assert!(matches!(
        watcher.cancel("sam"),
        Err(Error::BusyElsewhere(_))
    ));

    other.cancel("sam").unwrap();
    wait_for_status(&mut updates, Status::Idle).await;
    assert_eq!(watcher.status("sam"), Status::Idle);
    watcher.cancel("sam").unwrap();
}

#[tokio::test]
async fn agents_changed_by_another_process_reload_the_list() {
    let hub = Hub::new(&["sam"]);
    let watcher = hub.supervisor();
    watcher.watch_other_processes(WATCH);
    let mut updates = watcher.subscribe();

    hub.create("ria");
    while !matches!(next(&mut updates).await, Update::AgentsChanged) {}
}

#[tokio::test]
async fn the_hub_does_not_repeat_its_own_entries() {
    let hub = Hub::new(&["sam"]);
    let watcher = hub.supervisor();
    watcher.watch_other_processes(WATCH);
    let mut updates = watcher.subscribe();
    let turn = watcher.send("sam", "hello").unwrap();
    wait_for_end(&mut updates, turn).await;
    tokio::time::sleep(WATCH * 5).await;

    let mut ids = Vec::new();
    while let Ok(update) = updates.try_recv() {
        if let Update::Entry(entry) = update {
            ids.push(entry.id);
        }
    }
    assert!(ids.is_empty(), "sent again: {ids:?}");
}

#[tokio::test]
async fn messages_from_several_processes_run_in_the_order_they_were_sent() {
    let hub = Hub::new(&["sam"]);
    for round in 0..6 {
        let (busy, hub_like, terminal) = (hub.supervisor(), hub.supervisor(), hub.supervisor());
        busy.send("sam", "hang").unwrap();
        let mut updates = [hub_like.subscribe(), terminal.subscribe()];
        let first = hub_like.send("sam", "first").unwrap();
        tokio::time::sleep(Duration::from_millis(25)).await;
        let second = terminal.send("sam", "second").unwrap();
        tokio::time::sleep(Duration::from_millis(30 + round * 9)).await;
        busy.cancel("sam").unwrap();
        wait_for_end(&mut updates[0], first).await;
        wait_for_end(&mut updates[1], second).await;

        let history = hub_like.store().history("sam", 500).unwrap();
        assert_eq!(turn_contents(&history, first).last(), Some(&Content::Done));
        let ended = |turn| {
            let entries = history.iter().filter(|entry| entry.turn == turn);
            entries.map(|entry| entry.id).max()
        };
        assert!(ended(first) < ended(second));
    }
    let claims = hub.root.path().join("agents/sam/turns").read_dir().unwrap();
    assert_eq!(claims.count(), 0);
}
