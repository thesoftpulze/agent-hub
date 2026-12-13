use std::path::PathBuf;
use std::process::ExitCode;

use agent_core::{Home, Registry, Result, Store, Supervisor, tool_server};

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some(tool_server::COMMAND) {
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
