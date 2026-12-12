use laravel::embed::Embedded;
use laravel::prelude::*;

static FILES: Embedded = laravel::embed!("../../frontend/dist");

pub fn routes(route: &mut Router) {
    route.fallback(show);
}

/// Serves a built file, or the page itself for every other address so the UI can route it.
async fn show(request: Request) -> laravel::Result<Response> {
    let path = request.path().trim_start_matches('/').to_owned();
    if let Some(file) = FILES.get(&path) {
        let cache = if path.starts_with("assets/") {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        return Ok(file
            .with_header("content-type", content_type(&path))
            .with_header("cache-control", cache));
    }
    if path.starts_with("assets/") {
        laravel::abort!(404);
    }
    let index = FILES.get("index.html").unwrap_or_default();
    Ok(index
        .with_header("content-type", content_type("index.html"))
        .with_header("cache-control", "no-cache"))
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}
