use std::path::PathBuf;
use std::process::ExitCode;

use agent_core::{Home, Registry, Result, Store, Supervisor, tool_server};

fn main() -> ExitCode {
    let first = std::env::args().nth(1);
    // The web framework would print its own name here.
    if matches!(first.as_deref(), Some("--version" | "-V")) {
        println!("Agent Hub {} by The SoftPulze", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if first.as_deref() == Some(tool_server::COMMAND) {
        return match tool_server::relay() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        };
    }
    match open() {
        Ok(supervisor) => web::configure(supervisor, domain()).run(),
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn open() -> Result<Supervisor> {
    let home = Home::locate(std::env::var_os("AGENT_HUB_HOME").map(PathBuf::from))?;
    let store = Store::open(&home)?;
    Ok(Supervisor::new(Registry::new(home), store))
}

fn domain() -> Option<String> {
    std::env::var("AGENT_HUB_DOMAIN")
        .ok()
        .filter(|domain| !domain.is_empty())
}
