use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::{Error, Home, Result, fs};

/// Held while an agent is working, so separate processes such as the hub and `agentctl`
/// take turns on the same agent. Released on drop.
pub struct AgentLock {
    _file: File,
}

impl AgentLock {
    pub async fn acquire(home: &Home, agent: &str) -> Result<Self> {
        let path = home.lock_file(agent);
        let file = File::create(&path).map_err(Error::io(&path))?;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Self { _file: file }),
                Err(TryLockError::WouldBlock) => {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
                Err(TryLockError::Error(error)) => return Err(Error::io(&path)(error)),
            }
        }
    }

    /// Whether some holder has the agent's lock right now. A lock held by this process
    /// counts too, so callers check their own work first.
    pub fn is_held(home: &Home, agent: &str) -> bool {
        is_locked(&home.lock_file(agent))
    }
}

/// Held from when a message is saved until its turn has ended. Without one, an unfinished
/// turn was abandoned by a process that is gone.
pub struct TurnClaim {
    path: PathBuf,
    _file: File,
}

impl TurnClaim {
    pub fn new(home: &Home, agent: &str, turn: i64) -> Result<Self> {
        let path = home.turn_file(agent, turn);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let file = File::create(&path).map_err(Error::io(&path))?;
        file.lock().map_err(Error::io(&path))?;
        Ok(Self { path, _file: file })
    }

    pub fn is_held(home: &Home, agent: &str, turn: i64) -> bool {
        is_locked(&home.turn_file(agent, turn))
    }

    pub fn forget(home: &Home, agent: &str, turn: i64) {
        let _ = std::fs::remove_file(home.turn_file(agent, turn));
    }
}

impl Drop for TurnClaim {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn is_locked(path: &Path) -> bool {
    File::open(path).is_ok_and(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
}
