//! The only place that opens and closes loans, so a copy's status and its
//! open loan never disagree.

use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::time::{Dates, ToSpan};
use laravel::validation::InvalidInput;

use crate::config::Library;
use crate::models::{BookCopy, CopyStatus, Loan, Member, User};

/// A broken loan rule, reported as a form error on `field`.
fn rule(field: &str, message: impl Into<String>) -> laravel::Error {
    InvalidInput::new().with(field, message).into()
}

/// Lend a copy to a member.
pub async fn issue(
    library: &Library,
    copy_id: i64,
    member_id: i64,
    due_at: Option<Date>,
    by: Option<&User>,
    note: Option<String>,
) -> laravel::Result<Loan> {
    let due_at = match due_at {
        Some(date) => date,
        None => library.default_due_at()?,
    };
    let issued_by = by.map(|user| user.id);
    let limit = library.max_active_loans;

    db::transaction(async |tx| {
        // Lock both rows so two librarians cannot lend the same copy, or push
        // the same member over the limit, at the same moment.
        db::query!(tx, "SELECT id FROM book_copies WHERE id = {copy_id} FOR UPDATE")
            .statement()
            .await?;
        db::query!(tx, "SELECT id FROM members WHERE id = {member_id} FOR UPDATE")
            .statement()
            .await?;

        let mut copy = BookCopy::find_or_fail(copy_id).await?;
        let member = Member::find_or_fail(member_id).await?;

        if !copy.is_available() {
            return Err(rule(
                "book_copy_id",
                format!(
                    "«{}» хувь одоогоор {} төлөвтэй тул зээлүүлэх боломжгүй.",
                    copy.inventory_no.as_deref().unwrap_or("?"),
                    copy.status.label(),
                ),
            ));
        }

        if !member.is_active {
            return Err(rule(
                "member_id",
                format!("{} уншигчийн эрх идэвхгүй байна.", member.name),
            ));
        }

        if limit > 0 {
            let open = member.open_loans().count().await?;

            if open >= limit as u64 {
                return Err(rule(
                    "member_id",
                    format!(
                        "{} уншигч аль хэдийн {limit} ном зээлсэн байна. Нэгийг нь буцаасны дараа дахин зээлүүлнэ үү.",
                        member.name
                    ),
                ));
            }
        }

        let loan = create!(Loan {
            book_copy_id: copy.id,
            member_id: member.id,
            issued_by,
            borrowed_at: laravel::now(),
            due_at,
            note,
        })
        .await?;

        update!(copy {
            status: CopyStatus::Borrowed
        })
        .await?;

        Ok(loan)
    })
    .await
}

/// Take a copy back. The copy may come back damaged or be reported lost.
pub async fn return_copy(
    loan_id: i64,
    by: Option<&User>,
    status: CopyStatus,
    note: Option<String>,
) -> laravel::Result<Loan> {
    if status == CopyStatus::Borrowed {
        return Err(rule("status", "Буцаасан хувийн төлөв «Зээлсэн» байж болохгүй."));
    }

    let returned_by = by.map(|user| user.id);

    db::transaction(async |tx| {
        db::query!(tx, "SELECT id FROM loans WHERE id = {loan_id} FOR UPDATE")
            .statement()
            .await?;

        let mut loan = Loan::find_or_fail(loan_id).await?;

        if !loan.is_open() {
            return Err(rule("loan", "Энэ зээл аль хэдийн хаагдсан байна."));
        }

        let note = match note.filter(|note| !note.trim().is_empty()) {
            Some(note) => Some(note),
            None => loan.note.clone(),
        };

        update!(loan {
            returned_at: laravel::now(),
            returned_by,
            note,
        })
        .await?;

        let mut copy = BookCopy::find_or_fail(loan.book_copy_id).await?;
        update!(copy { status }).await?;

        Ok(loan)
    })
    .await
}

/// Extend an open loan. Overdue loans are extended from today.
pub async fn renew(library: &Library, loan_id: i64, days: Option<i64>) -> laravel::Result<Loan> {
    let today = library.today()?;
    let days = days.unwrap_or(library.renew_days);

    db::transaction(async |tx| {
        db::query!(tx, "SELECT id FROM loans WHERE id = {loan_id} FOR UPDATE")
            .statement()
            .await?;

        let mut loan = Loan::find_or_fail(loan_id).await?;

        if !loan.is_open() {
            return Err(rule("loan", "Энэ зээл аль хэдийн хаагдсан байна."));
        }

        let from = if loan.due_at < today { today } else { loan.due_at };

        update!(loan {
            due_at: from.plus(days.days()),
            renewals += 1,
        })
        .await?;

        Ok(loan)
    })
    .await
}
