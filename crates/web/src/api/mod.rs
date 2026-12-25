mod agents;
mod error;
mod library;
mod questions;
mod session;
mod system;
mod updates;

use laravel::prelude::*;
use serde::de::DeserializeOwned;

use crate::guard;

pub fn routes(route: &mut Router) {
    route.get("/session", session::show);
    route
        .post("/session", session::store)
        .middleware(guard::slow_guessing);
    route.delete("/session", session::destroy);
    route.middleware(guard::signed_in).group(private);
}

fn private(route: &mut Router) {
    route.get("/agents", agents::index);
    route.post("/agents", agents::store);
    route.get("/broken-agents", agents::broken);
    route.get("/agents/{name}", agents::show);
    route.put("/agents/{name}", agents::update);
    route.delete("/agents/{name}", agents::destroy);
    route.get("/agents/{name}/history", agents::history);
    route.post("/agents/{name}/messages", agents::send);
    route.post("/agents/{name}/cancel", agents::cancel);
    route.post("/agents/{name}/restart", agents::restart);
    route.post("/agents/{name}/new-session", agents::new_session);
    route.put("/agents/{name}/skills/{skill}", agents::link_skill);
    route.delete("/agents/{name}/skills/{skill}", agents::unlink_skill);
    route.put("/agents/{name}/mcp/{server}", agents::allow_mcp);
    route.delete("/agents/{name}/mcp/{server}", agents::deny_mcp);
    route.post("/questions/{id}", questions::answer);
    route.get("/library", library::index);
    route.get("/library/skills/{skill}", library::skill);
    route.get("/activity", system::activity);
    route.get("/system", system::show);
    route.get("/system/update", system::update);
    route.get("/runtimes", system::runtimes);
    route.get("/updates", updates::stream);
}

#[laravel::query]
struct Page {
    limit: Option<u32>,
}

async fn limit(request: &Request) -> laravel::Result<u32> {
    Ok(request.query::<Page>().await?.limit.unwrap_or(200))
}

fn body<T: DeserializeOwned>(request: &Request) -> laravel::Result<T> {
    let content = request.content().map_or(&[][..], |content| content);
    serde_json::from_slice(content).map_err(|error| laravel::abort_with(422, error.to_string()))
}
