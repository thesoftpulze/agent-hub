use laravel::http::{Next, Request, Response, middleware};

/// Agents can run commands, so other websites open in the same browser must not reach
/// them. Checking the host also stops sites that point their own domain at this machine.
#[middleware]
pub async fn same_origin(request: Request, next: Next) -> laravel::Result<Response> {
    let host = request.header("host").unwrap_or_default();
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    let local = matches!(name, "localhost" | "127.0.0.1" | "[::1]");
    let same_origin = request
        .header("origin")
        .is_none_or(|origin| origin.split_once("://").is_some_and(|(_, o)| o == host));
    if local && same_origin {
        Ok(next.run(request).await)
    } else {
        laravel::abort!(403)
    }
}
