use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_command_creates_a_librarian(app: Application) -> laravel::Result<()> {
    app.command("library:librarian new@lms.local --name Шинэ")
        .expects_password("Нууц үг", "secret-password")
        .await
        .assert_successful();

    let user = User::first_where(User::email.eq("new@lms.local"))
        .await?
        .expect("created");
    assert_eq!(user.name, "Шинэ");
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_command_resets_an_existing_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("library:librarian {}", user.email))
        .expects_password("Нууц үг", "another-password")
        .await
        .assert_successful();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "another-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
