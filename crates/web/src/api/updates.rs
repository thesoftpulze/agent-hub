use agent_core::Supervisor;
use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use tokio::sync::broadcast::error::RecvError;

use crate::access::Access;

/// Sends everything that happens from now on. `resync` means some updates were missed and
/// the client should load its data again. Ends at the first update after signing out.
pub async fn stream(
    hub: Inject<Supervisor>,
    access: Inject<Access>,
    request: Request,
) -> EventStream {
    let mut updates = hub.subscribe();
    EventStream::channel(async move |sender| {
        loop {
            let update = updates.recv().await;
            if !access.allows(&request)? {
                return Ok(());
            }
            match update {
                Ok(update) => sender.send(Json(update)).await?,
                Err(RecvError::Lagged(_)) => sender.send(Event::new("resync", "")).await?,
                Err(RecvError::Closed) => return Ok(()),
            }
        }
    })
}
