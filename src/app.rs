use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::Proxies;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, config| {
            // The frontend writes these two cookies itself and reads them
            // back, so they must stay readable plain text.
            middleware.replace(EncryptCookies::except(["appearance", "sidebar_state"]));

            let proxies = &config.section::<Proxies>().trusted;
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies.iter().map(String::as_str));
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
