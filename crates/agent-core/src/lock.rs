use std::fs::{File, TryLockError};
use std::time::Duration;

use crate::{Error, Home, Result};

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
        let Ok(file) = File::open(home.lock_file(agent)) else {
            return false;
        };
        matches!(file.try_lock(), Err(TryLockError::WouldBlock))
    }
}
