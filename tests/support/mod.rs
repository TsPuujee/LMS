#![allow(dead_code)]

use app::models::{Book, BookCopy, CopyStatus, Loan, Member, User};
use app::services;
use laravel::model::create;

pub async fn librarian() -> laravel::Result<User> {
    User::factory().create().await
}

pub async fn copy() -> laravel::Result<BookCopy> {
    let mut copy = BookCopy::factory().create().await?;
    copy.number_if_missing().await?;
    BookCopy::find_or_fail(copy.id).await
}

pub async fn copy_of(book: &Book) -> laravel::Result<BookCopy> {
    let mut copy = create!(BookCopy {
        book,
        status: CopyStatus::Available
    })
    .await?;
    copy.number_if_missing().await?;
    BookCopy::find_or_fail(copy.id).await
}

pub async fn member() -> laravel::Result<Member> {
    let mut member = Member::factory().create().await?;
    member.number_if_missing().await?;
    Member::find_or_fail(member.id).await
}

/// Lend a fresh copy to `member` through the loan service.
pub async fn lend(member: &Member) -> laravel::Result<Loan> {
    let copy = copy().await?;
    services::loans::issue(&app::config::Library::get(), copy.id, member.id, None, None, None).await
}
