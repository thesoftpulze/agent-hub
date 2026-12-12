use agent_core::Supervisor;
use laravel::http::NoContent;
use laravel::prelude::*;
use serde::Deserialize;

use super::body;
use super::error::shown;

#[derive(Deserialize)]
struct Answer {
    approved: bool,
}

pub async fn answer(
    hub: Inject<Supervisor>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<NoContent> {
    let Answer { approved } = body(&request)?;
    hub.answer(id, approved).map_err(shown)?;
    Ok(NoContent)
}
