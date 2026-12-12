use std::path::PathBuf;
use std::time::Duration;

use agent_core::runtime::{OpenCode, Runtime};
use agent_core::{Home, Registry, RuntimeKind, Store, Supervisor};
use laravel::testing::prelude::*;
use serde_json::Value;
use tempfile::TempDir;

const FAKE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../agent-core/tests/fixtures/fake-opencode"
);

/// Deletes the data folder together with the application.
struct DataFolder(#[allow(dead_code, reason = "held for its Drop")] TempDir);

fn fake_runtime(_: RuntimeKind) -> Box<dyn Runtime> {
    Box::new(OpenCode::new(FAKE))
}

fn hub() -> Application {
    let root = tempfile::tempdir().unwrap();
    let skill = root.path().join("shared/skills/deploy");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(
        skill.join("SKILL.md"),
        "---\ndescription: Ships the app\n---\n",
    )
    .unwrap();
    let mcp = root.path().join("shared/mcp");
    std::fs::create_dir_all(&mcp).unwrap();
    std::fs::write(
        mcp.join("github.yaml"),
        "type: local\ncommand: [github-mcp]\nenv: {TOKEN: hunter2}\n",
    )
    .unwrap();

    let home = Home::new(root.path()).unwrap();
    let store = Store::open(&home).unwrap();
    let supervisor = Supervisor::with_runtimes(Registry::new(home), store, fake_runtime);
    web::configure(supervisor)
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(DataFolder(root));
        })
        .create()
}

fn sam() -> Value {
    json!({
        "name": "sam",
        "role": "Backend developer",
        "color": "moss",
        "runtime": "opencode",
        "provider": "opencode-go",
        "model": "glm",
        "workspace": null,
        "skills": ["deploy"],
        "mcp": [],
        "instructions": "Be brief.\n",
    })
}

async fn history_once_idle(app: &Application) -> Value {
    for _ in 0..200 {
        let agent: Value = app.get("/api/agents/sam").await.json();
        if agent["status"] != "busy" {
            return app.get("/api/agents/sam/history").await.json();
        }
        laravel::task::sleep(Duration::from_millis(25)).await;
    }
    panic!("the agent is still busy");
}

fn kinds(history: &Value) -> Vec<&str> {
    let entries = history.as_array().unwrap();
    entries
        .iter()
        .map(|entry| entry["kind"].as_str().unwrap())
        .collect()
}

#[laravel::test(app = hub)]
async fn agents_can_be_created_edited_and_deleted(app: Application) {
    let created = app.post("/api/agents").json(sam()).await;
    created.assert_ok();
    let agent: Value = app.get("/api/agents/sam").await.json();
    assert_eq!(agent["instructions"], "Be brief.\n");
    assert_eq!(agent["status"], "idle");
    assert!(PathBuf::from(agent["workspace_dir"].as_str().unwrap()).is_dir());

    let mut edited = sam();
    edited["role"] = json!("Tester");
    edited["skills"] = json!([]);
    app.put("/api/agents/sam").json(edited).await.assert_ok();
    let agents: Value = app.get("/api/agents").await.json();
    assert_eq!(agents[0]["role"], "Tester");
    assert_eq!(agents[0]["skills"], json!([]));

    app.delete("/api/agents/sam").await.assert_status(204);
    app.get("/api/agents/sam").await.assert_status(404);
}

#[laravel::test(app = hub)]
async fn mistakes_are_explained(app: Application) {
    app.post("/api/agents").json(sam()).await.assert_ok();
    let duplicate = app.post("/api/agents").json(sam()).await;
    duplicate.assert_status(409);
    let body: Value = duplicate.json();
    assert_eq!(body["message"], "agent 'sam' already exists");

    let mut unnamed = sam();
    unnamed["name"] = json!("../x");
    app.post("/api/agents")
        .json(unnamed)
        .await
        .assert_status(422);
    app.post("/api/agents/sam/messages")
        .json(json!({ "text": "  " }))
        .await
        .assert_status(422);
}

#[laravel::test(app = hub)]
async fn a_message_is_answered_and_saved(app: Application) {
    app.post("/api/agents").json(sam()).await.assert_ok();
    let text = "  indented\n";
    app.post("/api/agents/sam/messages")
        .json(json!({ "text": text }))
        .await
        .assert_ok();

    let history = history_once_idle(&app).await;
    assert_eq!(kinds(&history), ["user", "tool", "agent", "done"]);
    assert_eq!(history[0]["body"], text);
    let activity: Value = app.get("/api/activity?limit=2").await.json();
    assert_eq!(kinds(&activity), ["done", "agent"]);
}

#[laravel::test(app = hub)]
async fn a_turn_can_be_stopped(app: Application) {
    app.post("/api/agents").json(sam()).await.assert_ok();
    app.post("/api/agents/sam/messages")
        .json(json!({ "text": "hang" }))
        .await
        .assert_ok();
    app.post("/api/agents/sam/cancel").await.assert_status(204);
    assert_eq!(kinds(&history_once_idle(&app).await), ["user", "stopped"]);
}

#[laravel::test(app = hub)]
async fn access_can_be_granted_and_removed(app: Application) {
    app.post("/api/agents").json(sam()).await.assert_ok();
    app.put("/api/agents/sam/mcp/github")
        .await
        .assert_status(204);
    app.delete("/api/agents/sam/skills/deploy")
        .await
        .assert_status(204);
    app.put("/api/agents/sam/skills/nope")
        .await
        .assert_status(404);
    let agent: Value = app.get("/api/agents/sam").await.json();
    assert_eq!(agent["mcp"], json!(["github"]));
    assert_eq!(agent["skills"], json!([]));
}

#[laravel::test(app = hub)]
async fn the_library_never_reveals_secret_values(app: Application) {
    let library: Value = app.get("/api/library").await.json();
    assert_eq!(library["skills"][0]["description"], "Ships the app");
    assert_eq!(library["mcp"][0]["settings"], json!(["TOKEN"]));
    assert!(!library.to_string().contains("hunter2"));
}

#[laravel::test(app = hub)]
async fn runtimes_list_their_providers_and_models(app: Application) {
    let runtimes: Value = app.get("/api/runtimes").await.json();
    assert_eq!(runtimes[0]["name"], "opencode");
    assert_eq!(runtimes[0]["info"]["providers"][0]["name"], "OpenCode Go");
    assert_eq!(runtimes[0]["info"]["models"][1]["name"], "kimi");
}

#[laravel::test(app = hub)]
async fn other_websites_are_refused(app: Application) {
    for (header, value) in [
        ("origin", "https://evil.example"),
        ("origin", "null"),
        ("host", "evil.example"),
    ] {
        app.post("/api/agents")
            .header(header, value)
            .json(sam())
            .await
            .assert_status(403);
        app.get("/api/agents")
            .header(header, value)
            .await
            .assert_status(403);
    }
}

#[laravel::test(app = hub)]
async fn unknown_pages_show_the_ui_but_unknown_api_paths_fail(app: Application) {
    app.get("/agents/sam")
        .await
        .assert_ok()
        .assert_header("content-type", "text/html; charset=utf-8");
    app.get("/api/nope").await.assert_status(404);
    app.get("/assets/nope.js").await.assert_status(404);
}

#[laravel::test(app = hub)]
async fn answering_a_question_that_is_not_waiting_fails(app: Application) {
    app.post("/api/questions/1")
        .json(json!({ "approved": true }))
        .await
        .assert_status(409);
}

#[laravel::test(app = hub)]
async fn the_main_agent_cannot_be_given_access(app: Application) {
    let mut main = sam();
    main["name"] = json!("main");
    app.post("/api/agents").json(&main).await.assert_status(422);
    main["skills"] = json!([]);
    app.post("/api/agents").json(&main).await.assert_ok();
    app.put("/api/agents/main/mcp/github")
        .await
        .assert_status(422);
}
