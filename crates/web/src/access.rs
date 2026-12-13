use std::collections::HashMap;
use std::fs::{self, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use agent_core::Home;
use laravel::cookie::{Cookie, SameSite};
use laravel::hash;
use laravel::http::Request;
use laravel::time::ToSpan;
use sha2::{Digest, Sha256};

pub const COOKIE: &str = "agent_hub_session";
const SESSION_DAYS: i64 = 30;
const TOKEN_LENGTH: usize = 48;
pub const MIN_PASSWORD_LENGTH: usize = 12;

/// Expiry in Unix seconds, by session key.
type Sessions = HashMap<String, u64>;

/// The password and who is signed in, kept in the data folder's `sign-in/`.
pub struct Access {
    dir: PathBuf,
    domain: Option<String>,
    writing: Mutex<()>,
}

impl Access {
    pub fn new(home: &Home, domain: Option<String>) -> Self {
        Self {
            dir: home.root().join("sign-in"),
            domain,
            writing: Mutex::new(()),
        }
    }

    pub fn domain(&self) -> Option<&str> {
        self.domain.as_deref()
    }

    /// Browsers reach a container on this machine as plain `http://localhost`.
    fn has_https(&self) -> bool {
        self.domain
            .as_deref()
            .is_some_and(|domain| domain != "localhost")
    }

    /// On this machine alone a password is optional; with a domain it never is.
    pub fn is_required(&self) -> io::Result<bool> {
        Ok(self.domain.is_some() || self.password_hash()?.is_some())
    }

    pub fn allows(&self, request: &Request) -> io::Result<bool> {
        if !self.is_required()? {
            return Ok(true);
        }
        let (Some(hash), Some(token)) = (self.password_hash()?, request.cookie(COOKIE)) else {
            return Ok(false);
        };
        let expiry = self.sessions()?.get(&session_key(&hash, &token)).copied();
        Ok(expiry.is_some_and(|expiry| expiry > now()))
    }

    /// Also ends every session, because their keys depend on the password.
    pub async fn set_password(&self, password: &str) -> laravel::Result<()> {
        let hash = hash::make(password).await?;
        Ok(self.write(&self.password_file(), hash.as_str().as_bytes())?)
    }

    pub fn has_password(&self) -> io::Result<bool> {
        Ok(self.password_hash()?.is_some())
    }

    /// Returns the session's cookie if the password is right.
    pub async fn sign_in(&self, password: &str) -> laravel::Result<Option<Cookie>> {
        let Some(hash) = self.password_hash()? else {
            return Ok(None);
        };
        if !hash::check(password, &hash).await {
            return Ok(None);
        }
        let token = laravel::str::random(TOKEN_LENGTH);
        let expiry = now() + SESSION_DAYS as u64 * 24 * 60 * 60;
        self.change_sessions(|sessions| {
            sessions.insert(session_key(&hash, &token), expiry);
        })?;
        Ok(Some(
            Cookie::new(COOKIE, token)
                .max_age(SESSION_DAYS.days())
                .path("/")
                .secure(self.has_https())
                .http_only(true)
                .same_site(SameSite::Strict),
        ))
    }

    pub fn sign_out(&self, request: &Request) -> io::Result<()> {
        if let (Some(hash), Some(token)) = (self.password_hash()?, request.cookie(COOKIE)) {
            self.change_sessions(|sessions| {
                sessions.remove(&session_key(&hash, &token));
            })?;
        }
        Ok(())
    }

    fn password_hash(&self) -> io::Result<Option<String>> {
        read(&self.password_file())
    }

    fn sessions(&self) -> io::Result<Sessions> {
        match read(&self.sessions_file())? {
            Some(text) => Ok(serde_json::from_str(&text)?),
            None => Ok(Sessions::new()),
        }
    }

    fn change_sessions(&self, change: impl FnOnce(&mut Sessions)) -> io::Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut sessions = self.sessions()?;
        sessions.retain(|_, expiry| *expiry > now());
        change(&mut sessions);
        self.write(&self.sessions_file(), &serde_json::to_vec(&sessions)?)
    }

    fn write(&self, path: &Path, content: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        fs::set_permissions(&self.dir, Permissions::from_mode(0o700))?;
        let mut file = tempfile::NamedTempFile::new_in(&self.dir)?;
        file.write_all(content)?;
        file.persist(path)?;
        Ok(())
    }

    fn password_file(&self) -> PathBuf {
        self.dir.join("password")
    }

    fn sessions_file(&self) -> PathBuf {
        self.dir.join("sessions.json")
    }
}

fn read(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Only this is stored, so the sessions file can't be used to sign in.
fn session_key(password_hash: &str, token: &str) -> String {
    let digest = Sha256::new()
        .chain_update(password_hash)
        .chain_update(token)
        .finalize();
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
