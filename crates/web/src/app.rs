use std::net::IpAddr;

use agent_core::Supervisor;
use laravel::Application;
use laravel::config::Env;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::{
    ConvertEmptyStringsToNull, PreventRequestForgery, SpoofMethods, TrimStrings, TrustHosts,
};
use laravel::session::StartSession;

use crate::{api, guard, ui};

pub fn configure(supervisor: Supervisor) -> ApplicationBuilder {
    let home = supervisor.registry().home().root().display().to_string();
    Application::configure()
        // Keeps a `.env` or `public/` in whatever folder it is started from out of this app.
        .replace_env(Env::from_iter(std::env::vars()))
        .with_env("APP_BASE_PATH", home)
        .with_services(|app| {
            app.instance(supervisor);
        })
        .with_routing(|routing, _| {
            routing.api(api::routes).web(ui::routes);
        })
        .with_middleware(|middleware, _| {
            middleware
                .prepend(guard::same_origin)
                .remove::<TrustHosts>()
                .remove::<SpoofMethods>()
                .remove::<TrimStrings>()
                .remove::<ConvertEmptyStringsToNull>()
                .remove::<EncryptCookies>()
                .remove::<StartSession>()
                .remove::<PreventRequestForgery>();
        })
        .booted(async |app| {
            let host = &app.config().server.host;
            if is_loopback(host) {
                Ok(())
            } else {
                Err(laravel::Error::msg(format!(
                    "SERVER_HOST is {host}, but Agent Hub has no sign-in yet, so it only runs on this machine (127.0.0.1)"
                )))
            }
        })
}

fn is_loopback(host: &str) -> bool {
    host == "localhost" || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}
