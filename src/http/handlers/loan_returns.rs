use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::toast;
use crate::models::{Book, BookCopy, CopyStatus, Loan, User};
use crate::services;

#[laravel::input]
#[validate(authenticated)]
pub struct ReturnLoan {
    /// The condition of the copy when it came back.
    #[validate(label = "Хувийн төлөв")]
    pub status: Option<CopyStatus>,
    #[validate(max_length(255), label = "Тэмдэглэл")]
    pub note: Option<String>,
}

pub async fn store(
    loan: Loan,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ReturnLoan>,
) -> laravel::Result<Redirect> {
    let status = input.status.unwrap_or(CopyStatus::Available);

    if !status.is_manual() {
        invalid!(status => "Буцаасан хувийн төлөв «Зээлсэн» байж болохгүй.");
    }

    services::loans::return_copy(loan.id, Some(&user), status, input.note).await?;

    let copy = BookCopy::find_or_fail(loan.book_copy_id).await?;
    let book = Book::find_or_fail(copy.book_id).await?;

    toast::success(if status == CopyStatus::Available {
        format!("«{}» ном буцаагдлаа.", book.title)
    } else {
        format!("«{}» ном буцаагдлаа. Хувийн төлөв: {}.", book.title, status.label())
    })?;

    Ok(Redirect::back())
}
