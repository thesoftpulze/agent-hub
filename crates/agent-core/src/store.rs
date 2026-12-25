use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{Home, Result, RuntimeKind};

const SCHEMA: &str = "
    CREATE TABLE entries (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        agent TEXT NOT NULL,
        turn INTEGER,
        kind TEXT NOT NULL,
        text TEXT NOT NULL,
        created_at INTEGER NOT NULL DEFAULT (CAST(unixepoch('subsec') * 1000 AS INTEGER))
    );
    CREATE INDEX entries_by_turn ON entries (agent, turn, id);
    CREATE TABLE sessions (
        agent TEXT NOT NULL,
        runtime TEXT NOT NULL,
        session TEXT NOT NULL,
        PRIMARY KEY (agent, runtime)
    );
    PRAGMA user_version = 1;
";

/// History and runtime sessions, kept in `hub.db`.
pub struct Store {
    connection: Mutex<Connection>,
}

/// One line of an agent's history. A turn is identified by the id of the message
/// that started it.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Entry {
    pub id: i64,
    pub agent: String,
    pub turn: i64,
    #[serde(flatten)]
    pub content: Content,
    /// Unix time in milliseconds.
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "kind", content = "body", rename_all = "lowercase")]
pub enum Content {
    /// A turn starts with a message from the user or from the main agent.
    User(String),
    Main(String),
    Agent(String),
    Tool(ToolCall),
    /// The main agent waits for the user to allow something.
    Ask(Ask),
    Answer(Answer),
    /// Something the main agent changed.
    Action(String),
    /// A finished turn ends with exactly one of `Done`, `Error` or `Stopped`.
    Done,
    Error(String),
    Stopped,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub input: Value,
    #[serde(default)]
    pub output: Option<String>,
    /// Unified diff of the files the tool changed, if it reports one.
    #[serde(default)]
    pub diff: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ask {
    pub text: String,
    /// Longer text to review, such as new instructions.
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Answer {
    /// Id of the entry with the question.
    pub ask: i64,
    pub approved: bool,
}

impl Store {
    pub fn open(home: &Home) -> Result<Self> {
        let path = home.database_file();
        home.create()?;
        Ok(Self {
            connection: Mutex::new(connect(&path)?),
        })
    }

    /// The agent's latest entries, oldest first, with each turn's entries together.
    pub fn history(&self, agent: &str, limit: u32) -> Result<Vec<Entry>> {
        let connection = self.connection();
        let mut statement = connection.prepare_cached(
            "SELECT id, agent, turn, kind, text, created_at FROM entries
             WHERE agent = ?1 ORDER BY turn DESC, id DESC LIMIT ?2",
        )?;
        let mut entries = statement
            .query_map(params![agent, limit], read_entry)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        entries.reverse();
        Ok(entries)
    }

    /// The latest entries of all agents, newest first.
    pub fn activity(&self, limit: u32) -> Result<Vec<Entry>> {
        Ok(self
            .connection()
            .prepare_cached(
                "SELECT id, agent, turn, kind, text, created_at FROM entries
                 ORDER BY id DESC LIMIT ?1",
            )?
            .query_map([limit], read_entry)?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Entries saved after `id`, by any process, oldest first.
    pub fn entries_after(&self, id: i64, limit: u32) -> Result<Vec<Entry>> {
        Ok(self
            .connection()
            .prepare_cached(
                "SELECT id, agent, turn, kind, text, created_at FROM entries
                 WHERE id > ?1 ORDER BY id LIMIT ?2",
            )?
            .query_map(params![id, limit], read_entry)?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn last_id(&self) -> Result<i64> {
        Ok(self
            .connection()
            .query_row("SELECT COALESCE(MAX(id), 0) FROM entries", [], |row| {
                row.get(0)
            })?)
    }

    /// All entries of one turn, oldest first.
    pub fn turn(&self, turn: i64) -> Result<Vec<Entry>> {
        Ok(self
            .connection()
            .prepare_cached(
                "SELECT id, agent, turn, kind, text, created_at FROM entries
                 WHERE turn = ?1 ORDER BY id",
            )?
            .query_map([turn], read_entry)?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub(crate) fn is_finished(&self, turn: i64) -> Result<bool> {
        Ok(self.turn(turn)?.iter().any(|entry| {
            matches!(
                entry.content,
                Content::Done | Content::Error(_) | Content::Stopped
            )
        }))
    }

    /// Saves the message once `claim` has succeeded for its turn, so other processes never
    /// see an unclaimed one.
    pub(crate) fn start_turn<T>(
        &self,
        agent: &str,
        message: &Content,
        claim: impl FnOnce(i64) -> Result<T>,
    ) -> Result<(Entry, T)> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let id = insert(&transaction, agent, None, message)?;
        transaction.execute("UPDATE entries SET turn = id WHERE id = ?1", [id])?;
        let entry = find_entry(&transaction, id)?;
        let claim = claim(id)?;
        transaction.commit()?;
        Ok((entry, claim))
    }

    pub(crate) fn add(&self, agent: &str, turn: i64, content: &Content) -> Result<Entry> {
        let connection = self.connection();
        let id = insert(&connection, agent, Some(turn), content)?;
        Ok(find_entry(&connection, id)?)
    }

    pub(crate) fn unfinished_turns(&self, agent: &str, before: i64) -> Result<Vec<i64>> {
        Ok(self
            .connection()
            .prepare_cached(
                "SELECT turn FROM entries WHERE agent = ?1 AND turn < ?2
                 GROUP BY turn HAVING SUM(kind IN ('done', 'error', 'stopped')) = 0
                 ORDER BY turn",
            )?
            .query_map(params![agent, before], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub(crate) fn session(&self, agent: &str, runtime: RuntimeKind) -> Result<Option<String>> {
        Ok(self
            .connection()
            .query_row(
                "SELECT session FROM sessions WHERE agent = ?1 AND runtime = ?2",
                params![agent, runtime.to_string()],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub(crate) fn set_session(
        &self,
        agent: &str,
        runtime: RuntimeKind,
        session: &str,
    ) -> Result<()> {
        self.connection().execute(
            "INSERT OR REPLACE INTO sessions (agent, runtime, session) VALUES (?1, ?2, ?3)",
            params![agent, runtime.to_string(), session],
        )?;
        Ok(())
    }

    pub(crate) fn clear_sessions(&self, agent: &str) -> Result<()> {
        self.connection()
            .execute("DELETE FROM sessions WHERE agent = ?1", [agent])?;
        Ok(())
    }

    pub(crate) fn delete_agent(&self, agent: &str) -> Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute("DELETE FROM sessions WHERE agent = ?1", [agent])?;
        transaction.execute("DELETE FROM entries WHERE agent = ?1", [agent])?;
        Ok(transaction.commit()?)
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn connect(path: &Path) -> Result<Connection> {
    let mut connection = Connection::open(path)?;
    connection.busy_timeout(Duration::from_secs(5))?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version == 0 {
        transaction.execute_batch(SCHEMA)?;
    }
    transaction.commit()?;
    Ok(connection)
}

fn insert(
    connection: &Connection,
    agent: &str,
    turn: Option<i64>,
    content: &Content,
) -> rusqlite::Result<i64> {
    let (kind, text) = match content {
        Content::User(text) => ("user", text.clone()),
        Content::Main(text) => ("main", text.clone()),
        Content::Agent(text) => ("agent", text.clone()),
        Content::Tool(call) => ("tool", serde_json::json!(call).to_string()),
        Content::Ask(ask) => ("ask", serde_json::json!(ask).to_string()),
        Content::Answer(answer) => ("answer", serde_json::json!(answer).to_string()),
        Content::Action(text) => ("action", text.clone()),
        Content::Done => ("done", String::new()),
        Content::Error(text) => ("error", text.clone()),
        Content::Stopped => ("stopped", String::new()),
    };
    connection.execute(
        "INSERT INTO entries (agent, turn, kind, text) VALUES (?1, ?2, ?3, ?4)",
        params![agent, turn, kind, text],
    )?;
    Ok(connection.last_insert_rowid())
}

fn find_entry(connection: &Connection, id: i64) -> rusqlite::Result<Entry> {
    connection.query_row(
        "SELECT id, agent, turn, kind, text, created_at FROM entries WHERE id = ?1",
        [id],
        read_entry,
    )
}

fn read_entry(row: &Row<'_>) -> rusqlite::Result<Entry> {
    let kind: String = row.get("kind")?;
    let text: String = row.get("text")?;
    let content = match kind.as_str() {
        "user" => Content::User(text),
        "main" => Content::Main(text),
        "agent" => Content::Agent(text),
        "tool" => Content::Tool(json(&text)?),
        "ask" => Content::Ask(json(&text)?),
        "answer" => Content::Answer(json(&text)?),
        "action" => Content::Action(text),
        "done" => Content::Done,
        "error" => Content::Error(text),
        "stopped" => Content::Stopped,
        _ => return Err(invalid_text(format!("unknown entry kind '{kind}'"))),
    };
    Ok(Entry {
        id: row.get("id")?,
        agent: row.get("agent")?,
        turn: row.get("turn")?,
        content,
        created_at: row.get("created_at")?,
    })
}

fn json<T: DeserializeOwned>(text: &str) -> rusqlite::Result<T> {
    serde_json::from_str(text).map_err(invalid_text)
}

fn invalid_text(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(3, Type::Text, error.into())
}
