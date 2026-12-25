use std::path::PathBuf;
use std::time::Duration;

use agent_core::manager::MAIN;
use agent_core::runtime::{OpenCode, Runtime};
use agent_core::store::{Content, Entry};
use agent_core::supervisor::Update;
use agent_core::{Agent, Color, Error, Home, Registry, RuntimeKind, Store, Supervisor};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::broadcast::Receiver;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake-opencode");

fn fake_runtime(_: RuntimeKind) -> Box<dyn Runtime> {
    Box::new(OpenCode::new(FAKE))
}

fn agent(name: &str) -> Agent {
    Agent {
        name: name.to_owned(),
        role: "Dev".into(),
        color: Color::Sky,
        runtime: RuntimeKind::OpenCode,
        provider: "opencode-go".into(),
        model: "glm".into(),
        workspace: None,
        skills: [].into(),
        mcp: [].into(),
    }
}

/// A main agent in the middle of a turn, and the connection its runtime would use.
struct Hub {
    _root: TempDir,
    supervisor: Supervisor,
    updates: Receiver<Update>,
    turn: i64,
    input: OwnedWriteHalf,
    output: Lines<BufReader<OwnedReadHalf>>,
}

impl Hub {
    async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let skill = root.path().join("shared/skills/deploy");
        std::fs::create_dir_all(&skill).unwrap();
        std::fs::write(skill.join("SKILL.md"), "").unwrap();

        let home = Home::new(root.path()).unwrap();
        let store = Store::open(&home).unwrap();
        let registry = Registry::new(home);
        registry.create(&agent(MAIN)).unwrap();
        registry.create(&agent("sam")).unwrap();
        let supervisor = Supervisor::with_runtimes(registry, store, fake_runtime);
        let updates = supervisor.subscribe();
        let turn = supervisor.send(MAIN, "use-tools").unwrap();

        let file = root.path().join("agents/main/workspace/socket");
        let socket = loop {
            if let Ok(path) = std::fs::read_to_string(&file) {
                break PathBuf::from(path.trim());
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        };
        let (output, input) = UnixStream::connect(socket).await.unwrap().into_split();
        Self {
            _root: root,
            supervisor,
            updates,
            turn,
            input,
            output: BufReader::new(output).lines(),
        }
    }

    async fn request(&mut self, method: &str, params: Value) {
        let request = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        let line = format!("{request}\n");
        self.input.write_all(line.as_bytes()).await.unwrap();
    }

    async fn start(&mut self, tool: &str, arguments: Value) {
        let params = json!({ "name": tool, "arguments": arguments });
        self.request("tools/call", params).await;
    }

    async fn response(&mut self) -> Value {
        let line = tokio::time::timeout(Duration::from_secs(10), self.output.next_line());
        let line = line.await.expect("timed out").unwrap().unwrap();
        serde_json::from_str::<Value>(&line).unwrap()["result"].take()
    }

    /// The tool's text, or its error.
    async fn result(&mut self) -> Result<String, String> {
        let result = self.response().await;
        let text = result["content"][0]["text"].as_str().unwrap().to_owned();
        if result["isError"] == true {
            Err(text)
        } else {
            Ok(text)
        }
    }

    async fn call(&mut self, tool: &str, arguments: Value) -> Result<String, String> {
        self.start(tool, arguments).await;
        self.result().await
    }

    /// Waits for the next question and returns its id and text.
    async fn question(&mut self) -> (i64, String) {
        loop {
            let update = tokio::time::timeout(Duration::from_secs(10), self.updates.recv());
            if let Update::Entry(Entry {
                id,
                content: Content::Ask(ask),
                ..
            }) = update.await.expect("timed out").unwrap()
            {
                return (id, ask.text);
            }
        }
    }

    fn registry(&self) -> &Registry {
        self.supervisor.registry()
    }
}

#[tokio::test]
async fn the_runtime_can_discover_the_tools() {
    let mut hub = Hub::new().await;
    hub.request("initialize", json!({ "protocolVersion": "2025-06-18" }))
        .await;
    assert_eq!(hub.response().await["protocolVersion"], "2025-06-18");
    hub.request("tools/list", json!({})).await;
    let tools = hub.response().await;
    assert!(tools.to_string().contains("\"create_agent\""));
}

#[tokio::test]
async fn routine_work_runs_directly() {
    let mut hub = Hub::new().await;
    let created =
        json!({ "name": "qa", "role": "Tester", "instructions": "Test it.", "model": "kimi" });
    assert_eq!(
        hub.call("create_agent", created).await.unwrap(),
        "Created qa"
    );
    let qa = hub.registry().get("qa").unwrap();
    assert_eq!((&*qa.provider, &*qa.model), ("opencode-go", "kimi"));
    assert_eq!(hub.registry().instructions("qa").unwrap(), "Test it.");

    hub.call("edit_agent", json!({ "name": "qa", "role": "QA lead" }))
        .await
        .unwrap();
    assert_eq!(hub.registry().get("qa").unwrap().role, "QA lead");

    let runtimes = hub.call("list_models", json!({})).await.unwrap();
    assert!(runtimes.contains("\"runtime\":\"claude-code\""));
    let switch = json!({ "name": "qa", "runtime": "claude-code", "model": "glm" });
    hub.call("edit_agent", switch).await.unwrap();
    let qa = hub.registry().get("qa").unwrap();
    assert_eq!(qa.runtime, RuntimeKind::ClaudeCode);

    let listed = hub.call("list_agents", json!({})).await.unwrap();
    assert!(listed.contains("QA lead") && !listed.contains("\"main\""));

    let reply = hub.call("message_agent", json!({ "name": "qa", "text": "hello" }));
    assert!(reply.await.unwrap().starts_with("hello|"));
    let chat = hub.supervisor.store().history("qa", 10).unwrap();
    assert_eq!(chat[0].content, Content::Main("hello".into()));
}

#[tokio::test]
async fn access_is_only_granted_after_confirmation() {
    let mut hub = Hub::new().await;
    let grant = json!({ "name": "sam", "skills": ["deploy"] });

    hub.start("grant_access", grant.clone()).await;
    let (id, text) = hub.question().await;
    assert_eq!(text, "Give sam access to the skill deploy?");
    assert!(hub.registry().get("sam").unwrap().skills.is_empty());
    hub.supervisor.answer(id, false).unwrap();
    assert!(hub.result().await.unwrap().contains("declined"));
    assert!(hub.registry().get("sam").unwrap().skills.is_empty());

    hub.start("grant_access", grant).await;
    let (id, _) = hub.question().await;
    hub.supervisor.answer(id, true).unwrap();
    hub.result().await.unwrap();
    assert!(hub.registry().get("sam").unwrap().skills.contains("deploy"));
    assert!(matches!(
        hub.supervisor.answer(id, true),
        Err(Error::NotWaiting)
    ));

    let create = json!({ "name": "qa", "role": "Tester", "skills": ["deploy"] });
    hub.start("create_agent", create).await;
    let (id, text) = hub.question().await;
    assert_eq!(text, "Create qa with access to the skill deploy?");
    assert!(hub.registry().get("qa").is_err());
    hub.supervisor.answer(id, true).unwrap();
    hub.result().await.unwrap();
    assert!(hub.registry().get("qa").unwrap().skills.contains("deploy"));
}

#[tokio::test]
async fn destructive_actions_wait_for_confirmation() {
    let mut hub = Hub::new().await;
    let before = hub.registry().instructions("sam").unwrap();
    let edit = json!({ "name": "sam", "instructions": "Do nothing." });
    hub.start("edit_agent", edit).await;
    let (id, _) = hub.question().await;
    assert_eq!(hub.registry().instructions("sam").unwrap(), before);
    hub.supervisor.answer(id, false).unwrap();
    hub.result().await.unwrap();
    assert_eq!(hub.registry().instructions("sam").unwrap(), before);

    let workspace = std::env::temp_dir();
    let edit = json!({ "name": "sam", "workspace": workspace });
    hub.start("edit_agent", edit).await;
    let (id, _) = hub.question().await;
    hub.supervisor.answer(id, false).unwrap();
    hub.result().await.unwrap();
    assert_eq!(hub.registry().get("sam").unwrap().workspace, None);

    hub.start("delete_agent", json!({ "name": "sam" })).await;
    let (id, _) = hub.question().await;
    hub.registry().get("sam").unwrap();
    hub.supervisor.answer(id, true).unwrap();
    assert_eq!(hub.result().await.unwrap(), "Deleted sam");
    assert!(hub.registry().get("sam").is_err());
}

#[tokio::test]
async fn the_main_agent_cannot_widen_its_own_limits() {
    let mut hub = Hub::new().await;
    for (tool, input) in [
        ("edit_agent", json!({ "name": MAIN, "model": "kimi" })),
        (
            "grant_access",
            json!({ "name": MAIN, "skills": ["deploy"] }),
        ),
        ("delete_agent", json!({ "name": MAIN })),
        ("message_agent", json!({ "name": MAIN, "text": "hi" })),
        ("create_agent", json!({ "name": MAIN, "role": "Boss" })),
    ] {
        let error = hub.call(tool, input).await.unwrap_err();
        assert_eq!(error, "you can't do this to yourself");
    }
    assert!(matches!(
        hub.registry().link_skill(MAIN, "deploy"),
        Err(Error::MainAgentLimits)
    ));
}

#[tokio::test]
async fn mistakes_are_explained_without_asking_the_user() {
    let mut hub = Hub::new().await;
    for (tool, input, expected) in [
        (
            "create_agent",
            json!({ "name": "sam", "role": "Dev" }),
            "already exists",
        ),
        (
            "create_agent",
            json!({ "name": "qa", "role": "QA", "skills": ["nope"] }),
            "not found",
        ),
        (
            "create_agent",
            json!({ "name": "qa", "role": "QA", "model": "made-up" }),
            "see list_models",
        ),
        ("delete_agent", json!({ "name": "nope" }), "not found"),
        (
            "delete_agent",
            json!({ "name": "sam", "force": true }),
            "unknown field",
        ),
        (
            "message_agent",
            json!({ "name": "sam", "text": "bad-model" }),
            "Model unavailable",
        ),
        ("shell", json!({}), "no tool"),
    ] {
        let error = hub.call(tool, input).await.unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}

#[tokio::test]
async fn stopping_the_turn_withdraws_its_question() {
    let mut hub = Hub::new().await;
    hub.start("delete_agent", json!({ "name": "sam" })).await;
    let (id, _) = hub.question().await;
    hub.supervisor.cancel(MAIN).unwrap();
    while !matches!(hub.updates.recv().await, Ok(Update::TurnEnded { turn, .. }) if turn == hub.turn)
    {
    }
    tokio::task::yield_now().await;
    assert!(matches!(
        hub.supervisor.answer(id, true),
        Err(Error::NotWaiting)
    ));
    hub.registry().get("sam").unwrap();
}
