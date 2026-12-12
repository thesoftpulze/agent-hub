use agent_core::Supervisor;
use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use tokio::sync::broadcast::error::RecvError;

/// Sends everything that happens from now on. `resync` means some updates were missed and
/// the client should load its data again.
pub async fn stream(hub: Inject<Supervisor>) -> EventStream {
    let mut updates = hub.subscribe();
    EventStream::channel(async move |sender| {
        loop {
            match updates.recv().await {
                Ok(update) => sender.send(Json(update)).await?,
                Err(RecvError::Lagged(_)) => sender.send(Event::new("resync", "")).await?,
                Err(RecvError::Closed) => return Ok(()),
            }
        }
    })
}
