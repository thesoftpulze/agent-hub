use std::path::PathBuf;
use std::time::Duration;

use agent_core::runtime::{OpenCode, Runtime};
use agent_core::{Home, Registry, RuntimeKind, Store, Supervisor};
use laravel::http::client;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

const FAKE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../agent-core/tests/fixtures/fake-opencode"
);

const DOMAIN: &str = "hub.example.com";
const PASSWORD: &str = "correct horse battery";

/// Deletes the data folder together with the application.
struct DataFolder(#[allow(dead_code, reason = "held for its Drop")] TempDir);

fn fake_runtime(_: RuntimeKind) -> Box<dyn Runtime> {
    Box::new(OpenCode::new(FAKE))
}

fn hub() -> Application {
    hub_at(None)
}

fn public_hub() -> Application {
    hub_at(Some(DOMAIN))
}

fn container_on_this_machine() -> Application {
    hub_at(Some("localhost"))
}

fn hub_at(domain: Option<&str>) -> Application {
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
    web::configure(supervisor, domain.map(str::to_owned))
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
async fn broken_files_are_named_and_the_rest_still_works(app: Application) {
    app.post("/api/agents").json(sam()).await.assert_ok();
    let system: Value = app.get("/api/system").await.json();
    let home = PathBuf::from(system["home"].as_str().unwrap());
    std::fs::create_dir(home.join("agents/bad")).unwrap();
    std::fs::write(home.join("agents/bad/agent.yaml"), "name: [").unwrap();
    std::fs::write(home.join("shared/mcp/bad.yaml"), "nope: 1").unwrap();

    let agents: Value = app.get("/api/agents").await.json();
    assert_eq!(agents.as_array().unwrap().len(), 1);
    let broken: Value = app.get("/api/broken-agents").await.json();
    assert_eq!(broken[0]["name"], "bad");
    let library: Value = app.get("/api/library").await.json();
    assert_eq!(library["mcp"][0]["name"], "github");
    let problem = library["problems"][0].as_str().unwrap();
    assert!(problem.contains("bad.yaml"), "{problem}");
}

#[laravel::test(app = hub)]
async fn system_says_how_the_hub_runs(app: Application) {
    let system: Value = app.get("/api/system").await.json();
    assert_eq!(system["version"], env!("CARGO_PKG_VERSION"));
    assert!(system["docker"].is_boolean());
}

#[laravel::test(app = hub)]
async fn settings_learns_about_a_newer_release(app: Application) {
    app.scope(async || {
        let http = client::fake().with(
            "api.github.com/repos/thesoftpulze/agent-hub/releases/latest",
            json!({ "tag_name": "v99.0.0" }),
        );
        let status: Value = app.get("/api/system/update").await.json();
        assert_eq!(status["latest"], "99.0.0");
        assert_eq!(status["available"], true);
        assert_eq!(status["current"], env!("CARGO_PKG_VERSION"));
        app.get("/api/system/update").await.assert_ok();
        http.assert_sent_count(1);
    })
    .await;
}

#[laravel::test(app = hub)]
async fn the_update_command_says_when_it_is_up_to_date(app: Application) {
    app.scope(async || {
        let _http = client::fake().with(
            "api.github.com/*",
            json!({ "tag_name": format!("v{}", env!("CARGO_PKG_VERSION")) }),
        );
        app.command("update --check")
            .await
            .assert_successful()
            .assert_error_output_contains("is up to date");
    })
    .await;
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

async fn set_password(app: &Application, password: &str) {
    app.command("password")
        .expects_password("New password", password)
        .expects_password("Repeat it", password)
        .await
        .assert_successful();
}

async fn sign_in(app: &Application, password: &str) -> TestResponse {
    app.post("/api/session")
        .json(json!({ "password": password }))
        .await
}

#[laravel::test(app = hub)]
async fn this_machine_needs_no_sign_in_until_a_password_is_set(app: Application) {
    let session: Value = app.get("/api/session").await.json();
    assert_eq!(session, json!({ "required": false, "signed_in": true }));
    app.get("/api/agents").await.assert_ok();

    set_password(&app, PASSWORD).await;
    let session: Value = app.get("/api/session").await.json();
    assert_eq!(session, json!({ "required": true, "signed_in": false }));
    app.get("/api/agents").await.assert_status(401);
}

#[laravel::test(app = public_hub)]
async fn a_public_hub_is_closed_until_you_sign_in(app: Application) {
    for path in ["/api/agents", "/api/updates", "/api/system", "/api/library"] {
        app.get(path).await.assert_status(401);
    }
    app.post("/api/agents").json(sam()).await.assert_status(401);
    app.get("/").await.assert_ok();
    sign_in(&app, PASSWORD).await.assert_status(409);

    set_password(&app, PASSWORD).await;
    sign_in(&app, "wrong").await.assert_status(422);
    let signed_in = sign_in(&app, PASSWORD).await;
    signed_in.assert_status(204);
    let cookie = signed_in.header("set-cookie").unwrap();
    for attribute in ["HttpOnly", "Secure", "SameSite=Strict", "Path=/"] {
        assert!(cookie.contains(attribute), "{attribute}: {cookie}");
    }
    app.get("/api/agents")
        .with_cookies_from(&signed_in)
        .await
        .assert_ok();
}

#[laravel::test(app = public_hub)]
async fn sessions_end_by_signing_out_or_changing_the_password(app: Application) {
    set_password(&app, PASSWORD).await;
    let phone = sign_in(&app, PASSWORD).await;
    let laptop = sign_in(&app, PASSWORD).await;

    app.delete("/api/session")
        .with_cookies_from(&phone)
        .await
        .assert_status(204);
    let agents = async |session| app.get("/api/agents").with_cookies_from(session).await;
    agents(&phone).await.assert_status(401);
    agents(&laptop).await.assert_ok();

    set_password(&app, "another long password").await;
    agents(&laptop).await.assert_status(401);
}

#[laravel::test(app = public_hub)]
async fn passwords_cannot_be_guessed_quickly(app: Application) {
    set_password(&app, PASSWORD).await;
    let from = async |client: &str, password: &str| {
        app.post("/api/session")
            .with_ip([172, 18, 0, 2])
            .header("x-forwarded-for", client)
            .json(json!({ "password": password }))
            .await
    };
    for _ in 0..5 {
        from("2001:db8::1", "wrong").await.assert_status(422);
    }
    from("2001:db8::2", PASSWORD).await.assert_status(429);
    from("203.0.113.5", PASSWORD).await.assert_status(204);
}

#[laravel::test(app = public_hub)]
async fn a_public_hub_only_answers_to_its_domain(app: Application) {
    let origin = format!("https://{DOMAIN}");
    let request = |host, origin: &str| {
        app.get("/api/session")
            .header("host", host)
            .header("origin", origin)
    };
    request(DOMAIN, &origin).await.assert_ok();
    request(DOMAIN, "https://evil.example")
        .await
        .assert_status(403);
    request("evil.example", "https://evil.example")
        .await
        .assert_status(403);
}

#[laravel::test(app = container_on_this_machine)]
async fn plain_http_works_on_this_machine_but_still_needs_the_password(app: Application) {
    app.get("/api/agents").await.assert_status(401);
    set_password(&app, PASSWORD).await;
    let signed_in = sign_in(&app, PASSWORD).await;
    assert!(!signed_in.header("set-cookie").unwrap().contains("Secure"));
}
