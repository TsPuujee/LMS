use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::Library;
use crate::config::library::DUE_SOON_DAYS;
use crate::http::resources::LoanJson;
use crate::models::{Book, BookCopy, CopyStatus, Loan, Member};

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let library = Library::get();
    let today = library.today()?;
    let relations = || (Loan::copy.with(BookCopy::book), Loan::member);

    let stats = json!({
        "books": Book::query().count().await?,
        "copies": BookCopy::query().count().await?,
        "available": BookCopy::query().filter(BookCopy::status.eq(CopyStatus::Available)).count().await?,
        "onLoan": Loan::query().filter(Loan::open()).count().await?,
        "overdue": Loan::query().filter(Loan::overdue(today)).count().await?,
        "members": Member::query().filter(Member::is_active.eq(true)).count().await?,
    });

    let overdue = Loan::query()
        .filter(Loan::overdue(today))
        .with(relations())
        .order_by(Loan::due_at)
        .limit(10)
        .get()
        .await?;

    let due_soon = Loan::query()
        .filter(Loan::due_soon(today, DUE_SOON_DAYS))
        .with(relations())
        .order_by(Loan::due_at)
        .limit(10)
        .get()
        .await?;

    let recent = Loan::query()
        .with(relations())
        .order_by(Loan::borrowed_at.desc())
        .order_by(Loan::id.desc())
        .limit(8)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats,
            overdueLoans => LoanJson::many(&overdue, &library, today),
            dueSoon => LoanJson::many(&due_soon, &library, today),
            recentLoans => LoanJson::many(&recent, &library, today),
        },
    ))
}
