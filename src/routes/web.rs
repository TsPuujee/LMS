use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    auth, book_copies, books, categories, dashboard, loan_history, loan_renewals, loan_returns, loans, lookups,
    members, passwords, settings,
};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/dashboard");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/forgot-password", passwords::show_forgot_password);
        route.post("/forgot-password", passwords::send_reset_link);
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route.post("/reset-password", passwords::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route.get("/dashboard", dashboard::show);

        resource!(categories::{index, store, update, destroy});
        resource!(books);
        resource!(members);

        route.post("/books/{book}/copies", book_copies::store);
        route.put("/copies/{book_copy}", book_copies::update);
        route.delete("/copies/{book_copy}", book_copies::destroy);

        route.get("/loans", loans::index);
        route.get("/loans/create", loans::create);
        route.get("/loans/history", loan_history::index);
        route.post("/loans", loans::store);
        route.post("/loans/{loan}/return", loan_returns::store);
        route.post("/loans/{loan}/renew", loan_renewals::store);

        route.get("/lookup/members", lookups::members);
        route.get("/lookup/copies", lookups::copies);

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", settings::profile::edit);
        route.patch("/settings/profile", settings::profile::update);
        route.delete("/settings/profile", settings::profile::destroy);
        route.get("/settings/security", settings::security::edit);
        route
            .put("/settings/password", settings::security::update)
            .middleware(Throttle::per_minute(6));
        route.inertia("/settings/appearance", "settings/Appearance");
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
