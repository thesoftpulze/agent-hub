use std::collections::BTreeSet;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::manager::MAIN;
use crate::{Error, Home, Result};

/// The contents of `agent.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub color: Color,
    pub runtime: RuntimeKind,
    pub provider: String,
    pub model: String,
    /// Folder the agent works in. Defaults to `workspace/` in the agent's own folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<PathBuf>,
    #[serde(default)]
    pub skills: BTreeSet<String>,
    #[serde(default)]
    pub mcp: BTreeSet<String>,
}

impl Agent {
    pub fn is_main(&self) -> bool {
        self.name == MAIN
    }

    pub fn workspace_dir(&self, home: &Home) -> PathBuf {
        self.workspace
            .clone()
            .unwrap_or_else(|| home.default_workspace(&self.name))
    }
}

/// How the agent is tinted in the UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    #[default]
    Sky,
    Coral,
    Lilac,
    Moss,
    Rose,
    Mint,
}

impl Color {
    pub const ALL: [Self; 6] = [
        Self::Sky,
        Self::Coral,
        Self::Lilac,
        Self::Moss,
        Self::Rose,
        Self::Mint,
    ];
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Sky => "sky",
            Self::Coral => "coral",
            Self::Lilac => "lilac",
            Self::Moss => "moss",
            Self::Rose => "rose",
            Self::Mint => "mint",
        })
    }
}

impl FromStr for Color {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|color| color.to_string() == name)
            .ok_or_else(|| {
                let names = Self::ALL.map(|color| color.to_string()).join(", ");
                format!("unknown color '{name}', expected one of: {names}")
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeKind {
    #[serde(rename = "opencode")]
    OpenCode,
    #[serde(rename = "claude-code")]
    ClaudeCode,
}

impl RuntimeKind {
    pub fn default_provider(self) -> &'static str {
        match self {
            Self::OpenCode => "opencode-go",
            Self::ClaudeCode => "claude",
        }
    }

    pub const ALL: [Self; 2] = [Self::OpenCode, Self::ClaudeCode];
}

impl fmt::Display for RuntimeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OpenCode => "opencode",
            Self::ClaudeCode => "claude-code",
        })
    }
}

impl FromStr for RuntimeKind {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|runtime| runtime.to_string() == name)
            .ok_or_else(|| {
                let names = Self::ALL.map(|runtime| runtime.to_string()).join(", ");
                format!("unknown runtime '{name}', expected one of: {names}")
            })
    }
}

/// Names become folder and file names, so this also keeps them inside the data folder.
pub(crate) fn validate_name(name: &str) -> Result<()> {
    let valid = name.len() <= 64
        && name.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if valid {
        Ok(())
    } else {
        Err(Error::InvalidName(name.to_owned()))
    }
}
