use laravel::time::civil::Date;
use serde::Serialize;

use crate::config::Library;
use crate::config::library::ymd;
use crate::http::resources::loan::{BookSummary, LoanJson};
use crate::models::{BookCopy, CopyStatus};

#[derive(Clone, Debug, Serialize)]
pub struct BookCopyJson {
    pub id: i64,
    pub book_id: i64,
    pub inventory_no: Option<String>,
    pub status: CopyStatus,
    pub shelf: Option<String>,
    /// "YYYY-MM-DD".
    pub acquired_at: Option<String>,
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book: Option<BookSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_loan: Option<Option<LoanJson>>,
}

impl BookCopyJson {
    pub fn new(copy: &BookCopy, library: &Library, today: Date) -> Self {
        let open_loan = copy
            .open_loan
            .try_loaded()
            .map(|loan| loan.as_ref().map(|loan| LoanJson::new(loan, library, today)));

        Self {
            id: copy.id,
            book_id: copy.book_id,
            inventory_no: copy.inventory_no.clone(),
            status: copy.status,
            shelf: copy.shelf.clone(),
            acquired_at: copy.acquired_at.as_ref().map(ymd),
            note: copy.note.clone(),
            book: copy.book.try_loaded().map(BookSummary::from),
            open_loan,
        }
    }
}
