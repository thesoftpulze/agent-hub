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
}
