use laravel::time::civil::Date;
use serde::Serialize;

use crate::config::Library;
use crate::config::library::ymd;
use crate::models::{Book, BookCopy, CopyStatus, Loan, Member, User};

#[derive(Clone, Debug, Serialize)]
pub struct BookSummary {
    pub id: i64,
    pub title: String,
    pub author: String,
}

impl From<&Book> for BookSummary {
    fn from(book: &Book) -> Self {
        Self {
            id: book.id,
            title: book.title.clone(),
            author: book.author.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct MemberSummary {
    pub id: i64,
    pub member_no: Option<String>,
    pub name: String,
    pub phone: Option<String>,
}

impl From<&Member> for MemberSummary {
    fn from(member: &Member) -> Self {
        Self {
            id: member.id,
            member_no: member.member_no.clone(),
            name: member.name.clone(),
            phone: member.phone.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct UserSummary {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct LoanCopy {
    pub id: i64,
    pub book_id: i64,
    pub inventory_no: Option<String>,
    pub status: CopyStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book: Option<BookSummary>,
}

impl From<&BookCopy> for LoanCopy {
    fn from(copy: &BookCopy) -> Self {
        Self {
            id: copy.id,
            book_id: copy.book_id,
            inventory_no: copy.inventory_no.clone(),
            status: copy.status,
            book: copy.book.try_loaded().map(BookSummary::from),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct LoanJson {
    pub id: i64,
    pub book_copy_id: i64,
    pub member_id: i64,
    pub issued_by: Option<i64>,
    pub returned_by: Option<i64>,
    /// "YYYY-MM-DD HH:MM" in library time.
    pub borrowed_at: String,
    /// "YYYY-MM-DD".
    pub due_at: String,
    pub returned_at: Option<String>,
    pub renewals: i32,
    pub note: Option<String>,
    pub is_overdue: bool,
    pub days_overdue: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy: Option<LoanCopy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<MemberSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<Option<UserSummary>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver: Option<Option<UserSummary>>,
}

fn user_summary(user: &Option<User>) -> Option<UserSummary> {
    user.as_ref().map(|user| UserSummary {
        id: user.id,
        name: user.name.clone(),
    })
}

impl LoanJson {
    pub fn new(loan: &Loan, library: &Library, today: Date) -> Self {
        Self {
            id: loan.id,
            book_copy_id: loan.book_copy_id,
            member_id: loan.member_id,
            issued_by: loan.issued_by,
            returned_by: loan.returned_by,
            borrowed_at: library.local_datetime(&loan.borrowed_at),
            due_at: ymd(&loan.due_at),
            returned_at: loan.returned_at.as_ref().map(|at| library.local_datetime(at)),
            renewals: loan.renewals,
            note: loan.note.clone(),
            is_overdue: loan.is_overdue_on(today),
            days_overdue: loan.days_overdue_on(today),
            copy: loan.copy.try_loaded().map(LoanCopy::from),
            member: loan.member.try_loaded().map(MemberSummary::from),
            issuer: loan.issuer.try_loaded().map(user_summary),
            receiver: loan.receiver.try_loaded().map(user_summary),
        }
    }

    pub fn many(loans: &[Loan], library: &Library, today: Date) -> Vec<Self> {
        loans.iter().map(|loan| Self::new(loan, library, today)).collect()
    }
}
