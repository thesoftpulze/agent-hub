use laravel::http::NoContent;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use super::body;
use crate::access::{Access, COOKIE};

#[derive(Deserialize)]
struct SignIn {
    password: String,
}

pub async fn show(access: Inject<Access>, request: Request) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({
        "required": access.is_required()?,
        "signed_in": access.allows(&request)?,
    })))
}

pub async fn store(access: Inject<Access>, request: Request) -> laravel::Result<Response> {
    if !access.has_password()? {
        laravel::abort!(
            409,
            "No password is set yet. Run `agent-hub password` on the server."
        );
    }
    let SignIn { password } = body(&request)?;
    match access.sign_in(&password).await? {
        Some(cookie) => Ok(NoContent.into_response().with_cookie(cookie)),
        None => laravel::abort!(422, "That password is not right."),
    }
}

pub async fn destroy(access: Inject<Access>, request: Request) -> laravel::Result<Response> {
    access.sign_out(&request)?;
    Ok(NoContent.into_response().without_cookie(COOKIE))
}
