use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, ToSpan};
use serde::Serialize;

use crate::config::Library;
use crate::http::resources::LoanJson;
use crate::models::{BookCopy, Loan};

#[laravel::query]
#[derive(Serialize)]
pub struct HistoryFilters {
    #[default]
    pub search: String,
    #[default]
    pub status: String,
    pub from: Option<Date>,
    pub to: Option<Date>,
}

pub async fn index(Query(filters): Query<HistoryFilters>) -> laravel::Result<Page> {
    let library = Library::get();
    let today = library.today()?;
    let search = filters.search.trim().to_owned();

    // `from` and `to` are library-local calendar days.
    let from = match filters.from {
        Some(date) => Some(date.at(0, 0, 0, 0).in_tz(&library.timezone)?.timestamp()),
        None => None,
    };
    let until = match filters.to {
        Some(date) => Some(date.plus(1.day()).at(0, 0, 0, 0).in_tz(&library.timezone)?.timestamp()),
        None => None,
    };

    let loans = Loan::query()
        .with((
            Loan::copy.with(BookCopy::book),
            Loan::member,
            Loan::issuer,
            Loan::receiver,
        ))
        .filter((!search.is_empty()).then(|| Loan::matching(&search)))
        .when(filters.status == "open", |query| query.filter(Loan::open()))
        .when(filters.status == "returned", |query| query.filter(Loan::returned()))
        .when(filters.status == "overdue", |query| query.filter(Loan::overdue(today)))
        .filter(from.map(|from| Loan::borrowed_at.ge(from)))
        .filter(until.map(|until| Loan::borrowed_at.lt(until)))
        .order_by(Loan::borrowed_at.desc())
        .order_by(Loan::id.desc())
        .paginate(25)
        .await?
        .with_query_string();

    let loans = loans.map(|loan| LoanJson::new(&loan, &library, today));

    Ok(inertia::render("loans/History", props! { loans, filters => &filters }))
}
