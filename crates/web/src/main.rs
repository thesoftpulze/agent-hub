use std::path::PathBuf;
use std::process::ExitCode;

use agent_core::{Home, Registry, Result, Store, Supervisor};

fn main() -> ExitCode {
    match open() {
        Ok(supervisor) => web::configure(supervisor).run(),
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
