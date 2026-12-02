//! JSON shapes sent to the Vue pages. They keep the field names and date
//! formats the frontend reads (see `resources/js/types/models.ts`).

mod book_copy;
mod loan;
mod member;

pub use book_copy::BookCopyJson;
pub use loan::{BookSummary, LoanJson, MemberSummary};
pub use member::MemberListItem;
