use std::fs;
use std::path::PathBuf;

use agent_core::{Agent, Color, Error, Home, Registry, RuntimeKind, catalog};
use serde_json::{Value, json};
use tempfile::TempDir;

struct Hub {
    root: TempDir,
    registry: Registry,
}

impl Hub {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for skill in ["deploy", "pdf-tools"] {
            let dir = root.path().join("shared/skills").join(skill);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("SKILL.md"), "---\nname: x\n---\n").unwrap();
        }
        fs::create_dir_all(root.path().join("shared/mcp")).unwrap();
        let hub = Self {
            registry: Registry::new(Home::new(root.path()).unwrap()),
            root,
        };
        hub.write(
            "shared/mcp/github.yaml",
            "type: local\ncommand: [github-mcp, --stdio]\nenv:\n  TOKEN: ${GITHUB_TOKEN}\n",
        );
        hub.write(
            "shared/mcp/docs.yaml",
            "type: remote\nurl: https://example.com/mcp\nheaders:\n  Authorization: Bearer ${DOCS_TOKEN}\n",
        );
        hub
    }

    fn path(&self, path: &str) -> PathBuf {
        self.root.path().join(path)
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.path(path), text).unwrap();
    }

    fn opencode_config(&self, agent: &str) -> Value {
        let path = self.path(&format!("agents/{agent}/opencode/opencode.json"));
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    fn linked_skills(&self, agent: &str) -> Vec<String> {
        let dir = self.path(&format!("agents/{agent}/opencode/skills"));
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

fn agent(name: &str) -> Agent {
    Agent {
        name: name.into(),
        role: "Backend: \"dev\" # yes".into(),
        color: Color::Sky,
        runtime: RuntimeKind::OpenCode,
        provider: "opencode-go".into(),
        model: "4.70".into(),
        workspace: None,
        skills: ["deploy".to_owned()].into(),
        mcp: ["github".to_owned()].into(),
    }
}

#[test]
fn created_agent_survives_a_round_trip_through_its_file() {
    let hub = Hub::new();
    hub.registry.create(&agent("sam")).unwrap();

    assert_eq!(hub.registry.get("sam").unwrap(), agent("sam"));
    assert_eq!(hub.registry.list().unwrap(), [agent("sam")]);
    assert!(hub.path("agents/sam/workspace").is_dir());
    assert!(
        fs::read_to_string(hub.path("agents/sam/opencode/AGENTS.md"))
            .unwrap()
            .contains("You are sam")
    );
}

#[test]
fn creating_an_existing_agent_fails_and_keeps_its_files() {
    let hub = Hub::new();
    hub.registry.create(&agent("sam")).unwrap();
    hub.write("agents/sam/AGENTS.md", "custom");

    assert!(matches!(
        hub.registry.create(&agent("sam")),
        Err(Error::AgentExists(_))
    ));
    assert_eq!(
        fs::read_to_string(hub.path("agents/sam/AGENTS.md")).unwrap(),
        "custom"
    );
}

#[test]
fn unsafe_names_are_rejected() {
    let hub = Hub::new();
    for name in ["", "..", "../sam", "/tmp", "Sam", "a b", "-x"] {
        assert!(matches!(
            hub.registry.create(&agent(name)),
            Err(Error::InvalidName(_))
        ));
        assert!(matches!(
            hub.registry.delete(name),
            Err(Error::InvalidName(_))
        ));
    }
    hub.registry.create(&agent("sam")).unwrap();
    assert!(hub.registry.link_skill("sam", "../deploy").is_err());
    assert!(hub.registry.allow_mcp("sam", "../mcp/github").is_err());
}

#[test]
fn unknown_grants_are_rejected_without_changing_anything() {
    let hub = Hub::new();
    let mut invalid = agent("ria");
    invalid.skills.insert("nope".into());
    assert!(matches!(
        hub.registry.create(&invalid),
        Err(Error::UnknownSkill { .. })
    ));
    assert!(!hub.path("agents/ria").exists());

    hub.registry.create(&agent("sam")).unwrap();
    assert!(matches!(
        hub.registry.allow_mcp("sam", "nope"),
        Err(Error::UnknownMcpServer { .. })
    ));
    assert_eq!(hub.registry.get("sam").unwrap(), agent("sam"));
}

#[test]
fn skills_are_symlinks_that_follow_the_grants() {
    let hub = Hub::new();
    hub.registry.create(&agent("sam")).unwrap();
    hub.registry.link_skill("sam", "pdf-tools").unwrap();
    assert_eq!(hub.linked_skills("sam"), ["deploy", "pdf-tools"]);
    assert_eq!(
        fs::read_link(hub.path("agents/sam/opencode/skills/pdf-tools")).unwrap(),
        hub.path("shared/skills/pdf-tools")
    );

    hub.registry.unlink_skill("sam", "deploy").unwrap();
    assert_eq!(hub.linked_skills("sam"), ["pdf-tools"]);
    assert!(hub.path("shared/skills/deploy/SKILL.md").is_file());

    let config = hub.opencode_config("sam");
    let skill_rules: Vec<_> = config["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|rule| rule["action"] == "skill")
        .collect();
    assert_eq!(
        skill_rules,
        [
            &json!({ "action": "skill", "resource": "*", "effect": "deny" }),
            &json!({ "action": "skill", "resource": "pdf-tools", "effect": "allow" }),
        ]
    );
}

#[test]
fn mcp_config_contains_only_the_allowed_servers() {
    let hub = Hub::new();
    hub.registry.create(&agent("sam")).unwrap();
    assert_eq!(
        hub.opencode_config("sam")["mcp"]["servers"],
        json!({ "github": {
            "type": "local",
            "command": ["github-mcp", "--stdio"],
            "environment": { "TOKEN": "{env:GITHUB_TOKEN}" },
        }})
    );

    hub.registry.allow_mcp("sam", "docs").unwrap();
    hub.registry.deny_mcp("sam", "github").unwrap();
    assert_eq!(
        hub.opencode_config("sam")["mcp"]["servers"],
        json!({ "docs": {
            "type": "remote",
            "url": "https://example.com/mcp",
            "headers": { "Authorization": "Bearer {env:DOCS_TOKEN}" },
        }})
    );
}

#[test]
fn hand_edits_are_validated_and_applied_on_sync() {
    let hub = Hub::new();
    hub.registry.create(&agent("sam")).unwrap();
    let base = "name: sam\nrole: Dev\nprovider: opencode-go\nmodel: glm-5.3\n";

    hub.write(
        "agents/sam/agent.yaml",
        &format!("{base}runtime: opencode\nskills: [pdf-tools]\n"),
    );
    hub.registry
        .sync(&hub.registry.get("sam").unwrap())
        .unwrap();
    assert_eq!(hub.linked_skills("sam"), ["pdf-tools"]);

    for broken in [
        format!("{base}runtime: nope\n"),
        format!("{base}runtime: opencode\nskill: [deploy]\n"),
        format!("{base}runtime: opencode\n").replace("name: sam", "name: ria"),
    ] {
        hub.write("agents/sam/agent.yaml", &broken);
        assert!(matches!(
            hub.registry.get("sam"),
            Err(Error::InvalidFile { .. })
        ));
    }
}

#[test]
fn delete_leaves_shared_skills_and_custom_workspaces_alone() {
    let hub = Hub::new();
    let project = tempfile::tempdir().unwrap();
    fs::write(project.path().join("code.rs"), "").unwrap();
    let mut sam = agent("sam");
    sam.workspace = Some(project.path().to_owned());
    hub.registry.create(&sam).unwrap();

    hub.registry.delete("sam").unwrap();
    assert!(!hub.path("agents/sam").exists());
    assert!(hub.path("shared/skills/deploy/SKILL.md").is_file());
    assert!(project.path().join("code.rs").is_file());
    assert!(matches!(
        hub.registry.delete("sam"),
        Err(Error::AgentNotFound(_))
    ));
}

#[test]
fn the_catalog_lists_shared_skills_and_servers() {
    let hub = Hub::new();
    hub.write(
        "shared/skills/deploy/SKILL.md",
        "---\nname: deploy\ndescription: Ships the app\n---\nSteps",
    );
    fs::create_dir(hub.path("shared/skills/empty")).unwrap();

    let skills = catalog::skills(hub.registry.home()).unwrap();
    let listed: Vec<_> = skills
        .iter()
        .map(|skill| (skill.name.as_str(), skill.description.as_str()))
        .collect();
    assert_eq!(listed, [("deploy", "Ships the app"), ("pdf-tools", "")]);

    let servers = catalog::mcp_servers(hub.registry.home()).unwrap();
    let names: Vec<_> = servers.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["docs", "github"]);
}

#[test]
fn one_broken_file_does_not_hide_the_rest() {
    let hub = Hub::new();
    hub.registry.create(&agent("sam")).unwrap();
    fs::create_dir_all(hub.path("agents/bad")).unwrap();
    hub.write("agents/bad/agent.yaml", "name: [");
    hub.write("shared/mcp/bad.yaml", "nope: 1");

    assert_eq!(hub.registry.list().unwrap(), [agent("sam")]);
    let broken = hub.registry.broken().unwrap();
    assert_eq!(broken.len(), 1);
    assert_eq!(broken[0].0, "bad");

    let servers = catalog::mcp_servers(hub.registry.home()).unwrap();
    let usable: Vec<_> = servers
        .iter()
        .map(|(name, server)| (name.as_str(), server.is_ok()))
        .collect();
    assert_eq!(usable, [("bad", false), ("docs", true), ("github", true)]);
}

#[test]
fn missing_skills_can_be_taken_away_one_at_a_time() {
    let hub = Hub::new();
    let mut sam = agent("sam");
    sam.skills = ["deploy".to_owned(), "pdf-tools".to_owned()].into();
    hub.registry.create(&sam).unwrap();
    fs::remove_dir_all(hub.path("shared/skills")).unwrap();

    hub.registry.unlink_skill("sam", "deploy").unwrap();
    assert_eq!(
        hub.registry.get("sam").unwrap().skills,
        ["pdf-tools".to_owned()].into()
    );
    hub.registry.unlink_skill("sam", "pdf-tools").unwrap();
    assert!(hub.linked_skills("sam").is_empty());
}

#[test]
fn other_users_cannot_open_the_data_folder() {
    use std::os::unix::fs::PermissionsExt;
    let hub = Hub::new();
    let mode = || hub.root.path().metadata().unwrap().permissions().mode() & 0o777;
    fs::set_permissions(hub.root.path(), fs::Permissions::from_mode(0o755)).unwrap();
    agent_core::Store::open(hub.registry.home()).unwrap();
    assert_eq!(mode(), 0o700);
}
