//! Self-registration is disabled, so extra librarian accounts are added here:
//!
//!   cargo run -- library:librarian
//!   ./lms library:librarian            (in the production container)

use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create a librarian account (or reset its password).
#[command("library:librarian")]
pub async fn library_librarian(
    /// Login e-mail.
    email: Option<String>,
    /// Display name.
    #[arg(long)]
    name: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let email = match email {
        Some(email) => email,
        None => console.ask("И-мэйл").required(true).await?,
    };
    let email = email.trim().to_lowercase();

    let existing = User::first_where(User::email.eq(&email)).await?;

    let name = match (name, &existing) {
        (Some(name), _) => name,
        (None, Some(user)) => user.name.clone(),
        (None, None) => console.ask("Нэр").required(true).await?,
    };
    let password = console.password("Нууц үг").required(true).await?;

    let mut problems = Vec::new();

    if !email.contains('@') || email.len() > 255 {
        problems.push("И-мэйл хаяг буруу байна.");
    }

    if name.trim().is_empty() || name.len() > 255 {
        problems.push("Нэр хоосон эсвэл хэт урт байна.");
    }

    let min = if laravel::config().app.env.is_production() {
        12
    } else {
        8
    };
    if password.chars().count() < min {
        problems.push("Нууц үг хэт богино байна.");
    }

    if !problems.is_empty() {
        for problem in problems {
            console.error(problem);
        }

        return Ok(1);
    }

    match existing {
        Some(mut user) => {
            laravel::model::update!(user {
                name: name.as_str(),
                password: password.as_str(),
                email_verified_at: user.email_verified_at.unwrap_or_else(|| laravel::now().timestamp()),
            })
            .await?;

            console.success(format!("{email} хэрэглэгчийн нууц үг шинэчлэгдлээ."));
        }
        None => {
            create!(User {
                name: name.as_str(),
                email: email.as_str(),
                password: password.as_str(),
                email_verified_at: laravel::now(),
            })
            .await?;

            console.success(format!("Номын санч {email} үүслээ."));
        }
    }

    Ok(0)
}
