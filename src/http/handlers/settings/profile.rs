use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::http::toast;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255), label = "Нэр")]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user), label = "И-мэйл")]
    pub email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteProfile {
    #[validate(required, current_password, label = "Нууц үг")]
    pub password: Password,
}

pub async fn edit(session: Session) -> Page {
    let status: Option<String> = session.get("status");

    inertia::render(
        "settings/Profile",
        props! { mustVerifyEmail => false, status => status },
    )
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if form.email != user.email {
        update!(user {
            name: form.name,
            email: form.email,
            email_verified_at: None
        })
        .await?;
    } else {
        update!(user { name: form.name }).await?;
    }

    toast::success("Профайл шинэчлэгдлээ.")?;

    Ok(Redirect::to("/settings/profile"))
}

pub async fn destroy(auth: Auth<User>, Valid(_form): Valid<DeleteProfile>) -> laravel::Result<Redirect> {
    let user = auth.user().await?.or_abort(401)?;

    auth.logout().await?;
    user.delete().await?;

    Ok(Redirect::to("/"))
}
