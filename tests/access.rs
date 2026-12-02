use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    for path in [
        "/dashboard",
        "/books",
        "/members",
        "/loans",
        "/loans/history",
        "/categories",
        "/settings/profile",
    ] {
        app.get(path).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn lookups_answer_guests_with_401(app: Application) {
    app.get("/lookup/members")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn the_home_page_redirects_to_the_dashboard(app: Application) {
    app.get("/").await.assert_redirect_to("/dashboard");
}

#[laravel::test]
async fn registration_is_disabled(app: Application) {
    app.get("/register").await.assert_not_found();
}

#[laravel::test]
async fn the_health_route_answers(app: Application) {
    app.get("/up").await.assert_ok();
}

#[laravel::test]
async fn librarians_see_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .has("stats.books")
        .has("stats.onLoan")
        .has("overdueLoans")
        .has("dueSoon")
        .has("recentLoans")
        .equals("auth.user.email", user.email.as_str())
        .equals("sidebarOpen", true)
        .missing("auth.user.password");

    Ok(())
}
