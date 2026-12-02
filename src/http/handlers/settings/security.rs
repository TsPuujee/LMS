use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::settings::password_rules;
use crate::http::toast;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password, label = "Одоогийн нууц үг")]
    pub current_password: Password,
    #[validate(required, password, confirmed, label = "Шинэ нууц үг")]
    pub password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/Security", props! { passwordRules => password_rules() })
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    toast::success("Нууц үг шинэчлэгдлээ.")?;

    Ok(Redirect::back())
}
