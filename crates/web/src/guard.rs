use std::net::IpAddr;

use laravel::http::middleware::Throttle;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::Inject;

use crate::access::Access;

const SIGN_INS_PER_MINUTE: u32 = 5;

/// Agents can run commands, so other websites open in the same browser must not reach
/// them. Checking the host also stops sites that point their own domain at this machine.
#[middleware]
pub async fn same_origin(
    access: Inject<Access>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let host = request.header("host").unwrap_or_default();
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    let known = matches!(name, "localhost" | "127.0.0.1" | "[::1]")
        || access
            .domain()
            .is_some_and(|domain| domain.eq_ignore_ascii_case(name));
    let same_origin = request
        .header("origin")
        .is_none_or(|origin| origin.split_once("://").is_some_and(|(_, o)| o == host));
    if known && same_origin {
        Ok(next.run(request).await)
    } else {
        laravel::abort!(403)
    }
}

#[middleware]
pub async fn signed_in(
    access: Inject<Access>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if access.allows(&request)? {
        Ok(next.run(request).await)
    } else {
        laravel::abort!(401, "Sign in to continue.")
    }
}

#[middleware]
pub async fn slow_guessing(request: Request, next: Next) -> laravel::Result<Response> {
    Throttle::per_minute(SIGN_INS_PER_MINUTE)
        .bucket("sign-in")
        .by(network(request.ip()))
        .handle(request, next)
        .await
}

/// One IPv6 client usually has a whole /64 to pick addresses from.
fn network(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(ip) => ip.to_string(),
        IpAddr::V6(ip) => {
            let [a, b, c, d, ..] = ip.segments();
            format!("{a:x}:{b:x}:{c:x}:{d:x}::/64")
        }
    }
}
