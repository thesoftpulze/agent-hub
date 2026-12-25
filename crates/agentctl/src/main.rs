mod cli;

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use agent_core::store::{Ask, Content, Entry};
use agent_core::supervisor::Update;
use agent_core::{Agent, Home, Registry, Store, Supervisor, tool_server};
use anyhow::{Context, Result, bail};
use clap::Parser;

use cli::{AgentCommand, Cli, Command, CreateAgent, McpCommand, SkillCommand};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: Cli) -> Result<()> {
    let registry = Registry::new(Home::locate(cli.home)?);
    match cli.command {
        Command::Agent(command) => run_agent(registry, command).await,
        Command::Skill(command) => run_skill(&registry, command),
        Command::Mcp(command) => run_mcp(&registry, command),
        Command::Chat {
            agent,
            message,
            new,
        } => chat(registry, &agent, &message, new).await,
        Command::History { agent, limit } => history(&registry, &agent, limit),
        Command::HubTools => Ok(tool_server::relay()?),
    }
}

async fn run_agent(registry: Registry, command: AgentCommand) -> Result<()> {
    match command {
        AgentCommand::Create(args) => create(&registry, args),
        AgentCommand::List => list(&registry),
        AgentCommand::Show { name } => show(&registry, &name),
        AgentCommand::Delete { name, yes } => delete(registry, &name, yes).await,
    }
}

fn create(registry: &Registry, args: CreateAgent) -> Result<()> {
    let workspace = args
        .workspace
        .map(|path| {
            path.canonicalize()
                .with_context(|| format!("workspace {}", path.display()))
        })
        .transpose()?;
    let agent = Agent {
        name: args.name,
        role: args.role,
        color: args.color,
        runtime: args.runtime,
        provider: args
            .provider
            .unwrap_or_else(|| args.runtime.default_provider().to_owned()),
        model: args.model,
        workspace,
        skills: args.skills.into_iter().collect(),
        mcp: args.mcp.into_iter().collect(),
    };
    registry.create(&agent)?;
    println!("Created {}", agent.name);
    println!(
        "Instructions: {}",
        registry.home().instructions_file(&agent.name).display()
    );
    Ok(())
}

fn list(registry: &Registry) -> Result<()> {
    let agents = registry.list()?;
    let broken = registry.broken()?;
    for (name, error) in &broken {
        eprintln!("{name} can't be used: {error}");
    }
    if agents.is_empty() && broken.is_empty() {
        println!(
            "No agents yet. Create one with: agentctl agent create <name> --role <role> --model <model>"
        );
        return Ok(());
    }
    let width = agents.iter().map(|agent| agent.name.len()).max();
    for agent in agents {
        println!(
            "{:width$}  {}  {}/{}  {}",
            agent.name,
            agent.runtime,
            agent.provider,
            agent.model,
            agent.role,
            width = width.unwrap_or_default(),
        );
    }
    Ok(())
}

fn show(registry: &Registry, name: &str) -> Result<()> {
    let agent = registry.get(name)?;
    let home = registry.home();
    let names = |set: &std::collections::BTreeSet<String>| {
        if set.is_empty() {
            "none".to_owned()
        } else {
            set.iter().cloned().collect::<Vec<_>>().join(", ")
        }
    };
    println!("Name:          {}", agent.name);
    println!("Role:          {}", agent.role);
    println!("Runtime:       {}", agent.runtime);
    println!("Model:         {}/{}", agent.provider, agent.model);
    println!("Skills:        {}", names(&agent.skills));
    println!("MCP servers:   {}", names(&agent.mcp));
    println!("Workspace:     {}", agent.workspace_dir(home).display());
    println!("Instructions:  {}", home.instructions_file(name).display());
    Ok(())
}

async fn delete(registry: Registry, name: &str, yes: bool) -> Result<()> {
    registry.check_exists(name)?;
    let dir = registry.home().agent_dir(name);
    if !yes {
        eprint!(
            "Permanently delete {} and its chat history? [y/N] ",
            dir.display()
        );
        if !read_yes() {
            bail!("not deleted");
        }
    }
    supervisor(registry)?.delete(name).await?;
    println!("Deleted {name}");
    Ok(())
}

fn read_yes() -> bool {
    let _ = io::stderr().flush();
    let mut answer = String::new();
    io::stdin().lock().read_line(&mut answer).is_ok() && answer.trim().eq_ignore_ascii_case("y")
}

fn run_skill(registry: &Registry, command: SkillCommand) -> Result<()> {
    match command {
        SkillCommand::Link { agent, skill } => {
            registry.link_skill(&agent, &skill)?;
            println!("{agent} can now use skill {skill}");
        }
        SkillCommand::Unlink { agent, skill } => {
            registry.unlink_skill(&agent, &skill)?;
            println!("{agent} can no longer use skill {skill}");
        }
    }
    Ok(())
}

fn run_mcp(registry: &Registry, command: McpCommand) -> Result<()> {
    match command {
        McpCommand::Allow { agent, server } => {
            registry.allow_mcp(&agent, &server)?;
            println!("{agent} can now use MCP server {server}");
        }
        McpCommand::Deny { agent, server } => {
            registry.deny_mcp(&agent, &server)?;
            println!("{agent} can no longer use MCP server {server}");
        }
    }
    Ok(())
}

fn supervisor(registry: Registry) -> Result<Supervisor> {
    let store = Store::open(registry.home())?;
    Ok(Supervisor::new(registry, store))
}

/// Replies go to stdout; everything else goes to stderr.
async fn chat(registry: Registry, name: &str, message: &str, new: bool) -> Result<()> {
    let supervisor = supervisor(registry)?;
    if new {
        supervisor.new_session(name)?;
    }
    let mut updates = supervisor.subscribe();
    let turn = supervisor.send(name, message)?;
    let mut failure = None;
    // Whether the reply being written has already been shown piece by piece.
    let mut typed = false;
    loop {
        let update = tokio::select! {
            update = updates.recv() => update?,
            result = tokio::signal::ctrl_c() => {
                result?;
                supervisor.cancel(name)?;
                continue;
            }
        };
        match update {
            Update::Entry(entry) if entry.turn == turn => {
                let was_typed = std::mem::take(&mut typed);
                if was_typed {
                    println!();
                }
                match entry.content {
                    Content::Error(error) => failure = Some(error),
                    Content::Stopped => failure = Some("stopped".to_owned()),
                    Content::User(_) | Content::Main(_) => {}
                    Content::Agent(_) if was_typed => {}
                    Content::Ask(ask) => {
                        print_ask(&ask);
                        let supervisor = supervisor.clone();
                        // A separate thread, so Ctrl-C still stops the turn.
                        std::thread::spawn(move || {
                            let _ = supervisor.answer(entry.id, read_yes());
                        });
                    }
                    _ => print_entry(&entry),
                }
            }
            Update::Delta {
                agent,
                turn: of,
                text,
                ..
            } if agent == name && of == turn => {
                typed = true;
                print!("{text}");
                io::stdout().flush()?;
            }
            Update::TurnEnded { turn: ended, .. } if ended == turn => break,
            _ => {}
        }
    }
    match failure {
        Some(error) => bail!(error),
        None => Ok(()),
    }
}

fn history(registry: &Registry, name: &str, limit: u32) -> Result<()> {
    registry.get(name)?;
    for entry in Store::open(registry.home())?.history(name, limit)? {
        print_entry(&entry);
    }
    Ok(())
}

fn print_ask(ask: &Ask) {
    if let Some(detail) = &ask.detail {
        eprintln!("{detail}\n");
    }
    eprint!("{} [y/N] ", ask.text);
}

fn print_entry(entry: &Entry) {
    match &entry.content {
        Content::User(text) => println!("\nYou: {text}"),
        Content::Main(text) => println!("\nmain: {text}"),
        Content::Agent(text) => println!("{text}"),
        Content::Tool(call) => {
            eprintln!("> {} {}", call.name, call.input);
            if let Some(error) = &call.error {
                eprintln!("  failed: {error}");
            }
        }
        Content::Ask(ask) => {
            print_ask(ask);
            eprintln!();
        }
        Content::Answer(answer) => {
            eprintln!(
                "{}",
                if answer.approved {
                    "confirmed"
                } else {
                    "declined"
                }
            );
        }
        Content::Action(text) => eprintln!("* {text}"),
        Content::Done => {}
        Content::Error(error) => eprintln!("error: {error}"),
        Content::Stopped => eprintln!("stopped"),
    }
}
