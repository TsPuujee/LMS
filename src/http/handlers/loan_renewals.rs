use laravel::prelude::*;

use crate::config::Library;
use crate::config::library::ymd;
use crate::http::toast;
use crate::models::Loan;
use crate::services;

#[laravel::input]
#[validate(authenticated)]
pub struct RenewLoan {
    #[validate(min_value(1), max_value(90), label = "Сунгах хоног")]
    pub days: Option<i64>,
}

pub async fn store(loan: Loan, Valid(input): Valid<RenewLoan>) -> laravel::Result<Redirect> {
    let loan = services::loans::renew(&Library::get(), loan.id, input.days).await?;

    toast::success(format!("Зээлийн хугацаа {} хүртэл сунгагдлаа.", ymd(&loan.due_at)))?;

    Ok(Redirect::back())
}
