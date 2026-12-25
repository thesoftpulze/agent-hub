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

use crate::access::Access;
use crate::update::{Update, UpdateCheck};
use crate::{api, guard, password, ui};

/// Where a reverse proxy can be: this machine or a private network such as Docker's.
const PROXIES: [&str; 6] = [
    "127.0.0.0/8",
    "::1",
    "10.0.0.0/8",
    "172.16.0.0/12",
    "192.168.0.0/16",
    "fc00::/7",
];

/// `domain` is the address the hub is reached at through a reverse proxy with HTTPS.
pub fn configure(supervisor: Supervisor, domain: Option<String>) -> ApplicationBuilder {
    let home = supervisor.registry().home();
    let access = Access::new(home, domain.clone());
    let home = home.root().display().to_string();
    let behind_proxy = domain.is_some();
    Application::configure()
        // Keeps a `.env` or `public/` in whatever folder it is started from out of this app.
        .replace_env(Env::from_iter(std::env::vars()))
        .with_env("APP_BASE_PATH", home)
        .with_services(|app| {
            app.instance(supervisor);
            app.instance(access);
            app.instance(UpdateCheck::default());
        })
        .with_routing(|routing, _| {
            routing.api(api::routes).web(ui::routes);
        })
        .with_commands(|commands, _| {
            commands.add::<password::set_password>();
            commands.add::<Update>();
        })
        .with_middleware(move |middleware, _| {
            if behind_proxy {
                middleware.trust_proxies(PROXIES);
            }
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
        .booted(async move |app| {
            let host = &app.config().server.host;
            match &domain {
                Some(domain) if !is_domain(domain) => Err(laravel::Error::msg(format!(
                    "AGENT_HUB_DOMAIN is '{domain}', but it must be only a name, such as hub.example.com"
                ))),
                None if !is_loopback(host) => Err(laravel::Error::msg(format!(
                    "SERVER_HOST is {host}, so AGENT_HUB_DOMAIN must be set to the domain Agent Hub is reached at"
                ))),
                _ => Ok(()),
            }
        })
}

fn is_domain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
}

fn is_loopback(host: &str) -> bool {
    host == "localhost" || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}
