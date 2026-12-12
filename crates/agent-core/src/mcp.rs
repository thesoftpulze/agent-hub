use std::collections::BTreeMap;

use serde::Deserialize;

use crate::agent::validate_name;
use crate::{Error, Home, Result, fs};

/// The contents of `shared/mcp/<server>.yaml`. Values may use `${NAME}` to read an
/// environment variable when the agent runs.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum McpServer {
    Local {
        command: Vec<String>,
        #[serde(default)]
        env: BTreeMap<String, String>,
    },
    Remote {
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, String>,
    },
}

impl McpServer {
    pub fn load(home: &Home, name: &str) -> Result<Self> {
        validate_name(name)?;
        let path = home.mcp_file(name);
        if !path.is_file() {
            return Err(Error::UnknownMcpServer {
                name: name.to_owned(),
                path,
            });
        }
        fs::read_yaml(&path)
    }
}
