use agent_core::runtime::RuntimeInfo;
use agent_core::store::Entry;
use agent_core::{RuntimeKind, Supervisor};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use super::error::shown;
use super::limit;

#[derive(Serialize)]
pub struct Runtime {
    name: RuntimeKind,
    info: Option<RuntimeInfo>,
    error: Option<String>,
}

pub async fn show(hub: Inject<Supervisor>) -> Json<Value> {
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "home": hub.registry().home().root(),
        "docker": in_docker(),
    }))
}

/// Whether the hub runs in a container, so the UI can show commands that work there.
fn in_docker() -> bool {
    std::path::Path::new("/.dockerenv").exists()
}

pub async fn runtimes(hub: Inject<Supervisor>) -> Json<Vec<Runtime>> {
    let runtimes = hub.runtimes().await.into_iter();
    Json(
        runtimes
            .map(|(name, info)| match info {
                Ok(info) => Runtime {
                    name,
                    info: Some(info),
                    error: None,
                },
                Err(error) => Runtime {
                    name,
                    info: None,
                    error: Some(error.to_string()),
                },
            })
            .collect(),
    )
}

pub async fn activity(
    hub: Inject<Supervisor>,
    request: Request,
) -> laravel::Result<Json<Vec<Entry>>> {
    let limit = limit(&request).await?;
    Ok(Json(hub.store().activity(limit).map_err(shown)?))
}
