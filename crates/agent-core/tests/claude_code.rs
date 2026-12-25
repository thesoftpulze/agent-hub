use std::path::PathBuf;
use std::time::Duration;

use agent_core::runtime::{ClaudeCode, Event, EventStream, Runtime};
use agent_core::store::ToolCall;
use agent_core::{Agent, Color, Home, Registry, RuntimeKind};
use serde_json::{Value, json};
use tempfile::TempDir;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake-claude");

struct Hub {
    root: TempDir,
    home: Home,
}

impl Hub {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let home = Home::new(root.path()).unwrap();
        Self { root, home }
    }

    fn agent(&self, name: &str) -> Agent {
        Agent {
            name: name.into(),
            role: "Dev".into(),
            color: Color::Sky,
            runtime: RuntimeKind::ClaudeCode,
            provider: "claude".into(),
            model: "haiku".into(),
            workspace: None,
            skills: [].into(),
            mcp: [].into(),
        }
    }

    fn create(&self, agent: &Agent) {
        Registry::new(self.home.clone()).create(agent).unwrap();
    }

    fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.root.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    }

    fn config(&self, agent: &str, file: &str) -> Value {
        let path = self.home.agent_dir(agent).join("claude").join(file);
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn send(&self, agent: &Agent, message: &str, session: Option<&str>) -> EventStream {
        ClaudeCode::new(FAKE)
            .send(&self.home, agent, message, session, None)
            .unwrap()
    }
}

async fn collect(mut stream: EventStream) -> Vec<Event> {
    let mut events = Vec::new();
    while let Some(event) = stream.recv().await {
        events.push(event);
    }
    events
}

#[tokio::test]
async fn a_turn_streams_session_tools_and_text_then_done() {
    let hub = Hub::new();
    let agent = hub.agent("sam");
    hub.create(&agent);
    let mut events = collect(hub.send(&agent, "hi", Some("ses_0"))).await;

    let Event::Text(text) = events.remove(3) else {
        panic!("expected text, got {events:?}");
    };
    assert!(text.starts_with("hi|no key|--print"), "{text}");
    assert!(text.contains("--model haiku"), "{text}");
    assert!(text.contains("--include-partial-messages"), "{text}");
    assert!(text.contains("--setting-sources project"), "{text}");
    assert!(text.ends_with("--resume ses_0"), "{text}");
    assert_eq!(
        events,
        [
            Event::Session("ses_1".into()),
            Event::ToolCall(ToolCall {
                name: "lucky_roll_dice".into(),
                input: json!({}),
                output: None,
                diff: None,
                error: Some("no dice".into()),
            }),
            Event::ToolCall(ToolCall {
                name: "edit".into(),
                input: json!({ "file_path": "src/a.txt" }),
                output: Some("updated".into()),
                diff: Some("@@ -1,1 +1,1 @@\n-pear\n+mango".into()),
                error: None,
            }),
            Event::Done,
        ]
    );
}

#[tokio::test]
async fn replies_arrive_in_pieces_before_the_whole_text() {
    let hub = Hub::new();
    let agent = hub.agent("sam");
    hub.create(&agent);
    let events = collect(hub.send(&agent, "stream", None)).await;
    assert_eq!(
        events,
        [
            Event::TextDelta("Hel".into()),
            Event::TextDelta("lo".into()),
            Event::Session("ses_1".into()),
            Event::Text("Hello".into()),
            Event::Done,
        ]
    );
}

#[tokio::test]
async fn failures_end_with_a_single_error_and_keep_no_session() {
    let hub = Hub::new();
    let agent = hub.agent("sam");
    hub.create(&agent);
    for (message, error) in [
        ("signed-out", "Not logged in"),
        (
            "expired",
            "Claude no longer has this conversation. Start a new session.",
        ),
    ] {
        assert_eq!(
            collect(hub.send(&agent, message, None)).await,
            [Event::Error(error.into())]
        );
    }
}

#[tokio::test]
async fn commands_answer_through_the_result() {
    let hub = Hub::new();
    let agent = hub.agent("sam");
    hub.create(&agent);
    assert_eq!(
        collect(hub.send(&agent, "/context", None)).await,
        [Event::Text("10% used".into()), Event::Done]
    );
}

#[tokio::test]
async fn unknown_providers_are_refused() {
    let hub = Hub::new();
    let agent = Agent {
        provider: "openai".into(),
        ..hub.agent("sam")
    };
    hub.create(&agent);
    let result = ClaudeCode::new(FAKE).send(&hub.home, &agent, "hi", None, None);
    assert!(result.unwrap_err().to_string().contains("openai"));
}

#[tokio::test]
async fn a_closed_stream_ends_once_the_process_and_its_commands_have_stopped() {
    let hub = Hub::new();
    let agent = hub.agent("sam");
    hub.create(&agent);
    let workspace = agent.workspace_dir(&hub.home);
    let mut stream = hub.send(&agent, "hang", None);
    while !workspace.join("pid").exists() {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    stream.close();
    while stream.recv().await.is_some() {}
    assert!(workspace.join("stopped").exists());
}

#[test]
fn only_granted_skills_and_servers_are_configured() {
    let hub = Hub::new();
    let skill = hub.write(
        "shared/skills/pdf/SKILL.md",
        "---\nname: pdf\ndescription: PDFs\n---\n",
    );
    hub.write(
        "shared/mcp/lucky.yaml",
        "type: local\ncommand: [lucky, --fast]\nenv: { TOKEN: \"${LUCKY}\" }\n",
    );
    hub.write(
        "shared/mcp/docs.yaml",
        "type: remote\nurl: https://example.com/mcp\n",
    );
    hub.create(&Agent {
        skills: ["pdf".into()].into(),
        mcp: ["lucky".into(), "docs".into()].into(),
        ..hub.agent("sam")
    });

    let skill_dir = skill.parent().unwrap().canonicalize().unwrap();
    assert_eq!(
        hub.config("sam", "settings.json")["permissions"]["allow"],
        json!([
            "Bash",
            "WebFetch",
            "WebSearch",
            "Agent",
            "Skill(pdf)",
            format!("Read(/{}/**)", skill_dir.display()),
            "mcp__docs__*",
            "mcp__lucky__*",
        ])
    );
    assert_eq!(
        hub.config("sam", "mcp.json")["mcpServers"],
        json!({
            "docs": { "type": "http", "url": "https://example.com/mcp", "headers": {} },
            "lucky": {
                "type": "stdio",
                "command": "lucky",
                "args": ["--fast"],
                "env": { "TOKEN": "${LUCKY}" },
            },
        })
    );
}

#[tokio::test]
async fn the_main_agent_only_gets_the_hub_tools() {
    let hub = Hub::new();
    let main = hub.agent("main");
    hub.create(&main);
    assert_eq!(
        hub.config("main", "settings.json")["permissions"]["allow"],
        json!(["mcp__agent-hub__*"])
    );
    let servers = &hub.config("main", "mcp.json")["mcpServers"];
    assert_eq!(servers["agent-hub"]["args"], json!(["hub-tools"]));

    let events = collect(hub.send(&main, "hi", None)).await;
    let Some(Event::Text(text)) = events.iter().find(|e| matches!(e, Event::Text(_))) else {
        panic!("expected text, got {events:?}");
    };
    assert!(
        text.contains("--setting-sources  --tools  --disable-slash-commands"),
        "{text}"
    );
    assert!(!text.contains("--add-dir"), "{text}");
}

#[tokio::test]
async fn info_lists_the_signed_in_account() {
    let hub = Hub::new();
    let info = ClaudeCode::new(FAKE).info(&hub.home).await.unwrap();
    assert_eq!(info.providers[0].name, "Claude subscription (pro)");
    let models = info
        .models
        .iter()
        .filter(|model| model.provider == "claude");
    assert!(models.map(|model| &model.name).any(|name| name == "opus"));
}

#[tokio::test]
async fn a_command_left_running_does_not_keep_the_turn_open() {
    let hub = Hub::new();
    let agent = hub.agent("sam");
    hub.create(&agent);
    let turn = collect(hub.send(&agent, "background", None));
    let events = tokio::time::timeout(Duration::from_secs(3), turn)
        .await
        .expect("the turn ends with the runtime");
    assert_eq!(events.last(), Some(&Event::Done));
    assert!(events.iter().any(|event| matches!(event, Event::Text(_))));
}

#[test]
fn a_hub_that_exits_asks_the_runtime_to_stop() {
    let hub = Hub::new();
    let agent = hub.agent("sam");
    hub.create(&agent);
    let workspace = agent.workspace_dir(&hub.home);
    let wait_for = |file: &str| {
        let found = (0..200).any(|_| {
            std::thread::sleep(Duration::from_millis(20));
            workspace.join(file).exists()
        });
        assert!(found, "{file}");
    };
    let program = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let _events = program.block_on(async { hub.send(&agent, "hang", None) });
    wait_for("pid");
    drop(program);
    wait_for("stopped");
}
