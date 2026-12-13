use std::time::Duration;

use agent_core::runtime::{Event, EventStream, OpenCode, Runtime};
use agent_core::store::ToolCall;
use agent_core::{Agent, Color, Error, Home, Registry, RuntimeKind};
use serde_json::json;
use tempfile::TempDir;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake-opencode");

fn setup() -> (TempDir, Home, Agent) {
    let root = tempfile::tempdir().unwrap();
    let home = Home::new(root.path()).unwrap();
    let agent = Agent {
        name: "sam".into(),
        role: "Dev".into(),
        color: Color::Sky,
        runtime: RuntimeKind::OpenCode,
        provider: "opencode-go".into(),
        model: "glm".into(),
        workspace: None,
        skills: [].into(),
        mcp: [].into(),
    };
    Registry::new(home.clone()).create(&agent).unwrap();
    (root, home, agent)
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
    let (_root, home, agent) = setup();
    let stream = OpenCode::new(FAKE)
        .send(&home, &agent, "--hi there", Some("ses_0"), None)
        .unwrap();
    let config_dir = home.agent_dir("sam").join("opencode");
    assert_eq!(
        collect(stream).await,
        [
            Event::Session("ses_1".into()),
            Event::ToolCall(ToolCall {
                name: "read".into(),
                input: json!({ "path": "/x" }),
                output: None,
                diff: None,
                error: Some("Permission denied".into()),
            }),
            Event::Text(format!(
                "--hi there|run --standalone --format json --model opencode-go/glm --session ses_0|{}",
                config_dir.display()
            )),
            Event::Done,
        ]
    );
}

#[tokio::test]
async fn failures_end_with_a_single_error() {
    let (_root, home, agent) = setup();
    let opencode = OpenCode::new(FAKE);

    let events = collect(
        opencode
            .send(&home, &agent, "bad-model", None, None)
            .unwrap(),
    )
    .await;
    assert_eq!(
        events,
        [
            Event::Session("ses_1".into()),
            Event::Error("Model unavailable".into()),
        ]
    );

    let events = collect(
        opencode
            .send(&home, &agent, "busy-model", None, None)
            .unwrap(),
    )
    .await;
    assert!(
        matches!(&events[..], [_, Event::Error(message)] if message.contains("rate limit reached"))
    );

    let events = collect(opencode.send(&home, &agent, "crash", None, None).unwrap()).await;
    assert!(matches!(&events[..], [Event::Error(message)] if message.ends_with(": boom")));

    assert!(matches!(
        OpenCode::new("/missing").send(&home, &agent, "hi", None, None),
        Err(Error::RuntimeStart { .. })
    ));
}

#[tokio::test]
async fn dropping_the_stream_stops_the_process() {
    let (_root, home, agent) = setup();
    let stream = OpenCode::new(FAKE)
        .send(&home, &agent, "hang", None, None)
        .unwrap();
    let pid_file = agent.workspace_dir(&home).join("pid");
    let pid = wait_for(|| {
        std::fs::read_to_string(&pid_file)
            .ok()
            .filter(|pid| pid.ends_with('\n'))
    })
    .await;

    drop(stream);
    wait_for(|| (!is_running(pid.trim())).then_some(())).await;
}

async fn wait_for<T>(mut check: impl FnMut() -> Option<T>) -> T {
    for _ in 0..200 {
        if let Some(value) = check() {
            return value;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("timed out");
}

fn is_running(pid: &str) -> bool {
    std::process::Command::new("kill")
        .args(["-0", pid])
        .output()
        .unwrap()
        .status
        .success()
}
