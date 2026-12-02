use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::config::Library;
use crate::config::library::{DUE_SOON_DAYS, ymd};
use crate::http::resources::LoanJson;
use crate::http::toast;
use crate::models::{Book, BookCopy, CopyStatus, Loan, Member, User};
use crate::services;

#[laravel::input]
#[validate(authenticated)]
pub struct IssueLoan {
    #[validate(required.message("Уншигчаа сонгоно уу."), exists(Member::id), label = "Уншигч")]
    pub member_id: i64,
    #[validate(
        required.message("Зээлүүлэх номын хувийг сонгоно уу."),
        exists(BookCopy::id),
        label = "Номын хувь"
    )]
    pub book_copy_id: i64,
    #[validate(label = "Буцаах огноо")]
    pub due_at: Option<Date>,
    #[validate(max_length(255), label = "Тэмдэглэл")]
    pub note: Option<String>,
    #[serde(default)]
    pub another: bool,
}

#[laravel::query]
#[derive(Serialize)]
pub struct LoanFilters {
    #[default]
    pub search: String,
    #[default]
    pub status: String,
}

#[laravel::query]
pub struct Preselect {
    pub member: Option<i64>,
    pub copy: Option<i64>,
}

pub async fn index(Query(filters): Query<LoanFilters>) -> laravel::Result<Page> {
    let library = Library::get();
    let today = library.today()?;
    let search = filters.search.trim().to_owned();

    let loans = Loan::query()
        .filter(Loan::open())
        .with((Loan::copy.with(BookCopy::book), Loan::member))
        .filter((!search.is_empty()).then(|| Loan::matching(&search)))
        .when(filters.status == "overdue", |query| query.filter(Loan::overdue(today)))
        .when(filters.status == "due_soon", |query| {
            query.filter(Loan::due_soon(today, DUE_SOON_DAYS))
        })
        .order_by(Loan::due_at)
        .order_by(Loan::id)
        .paginate(20)
        .await?
        .with_query_string();

    let loans = loans.map(|loan| LoanJson::new(&loan, &library, today));

    let counts = serde_json::json!({
        "open": Loan::query().filter(Loan::open()).count().await?,
        "overdue": Loan::query().filter(Loan::overdue(today)).count().await?,
    });

    Ok(inertia::render(
        "loans/Index",
        props! {
            loans,
            filters => &filters,
            counts,
            renewDays => library.renew_days,
            returnStatusOptions => CopyStatus::options(true),
        },
    ))
}

pub async fn create(Query(preselect): Query<Preselect>) -> laravel::Result<Page> {
    let library = Library::get();

    let member = match preselect.member {
        Some(id) => {
            Member::query()
                .with_count(Member::open_loans)
                .filter(Member::id.eq(id))
                .first()
                .await?
        }
        None => None,
    };

    let copy = match preselect.copy {
        Some(id) => {
            BookCopy::query()
                .with(BookCopy::book)
                .filter(BookCopy::id.eq(id))
                .first()
                .await?
        }
        None => None,
    };

    Ok(inertia::render(
        "loans/Create",
        props! {
            member,
            copy,
            defaultDueAt => ymd(&library.default_due_at()?),
            loanDays => library.loan_days,
            maxActiveLoans => library.max_active_loans,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<IssueLoan>,
) -> laravel::Result<Redirect> {
    let library = Library::get();

    if let Some(due_at) = input.due_at
        && due_at < library.today()?
    {
        invalid!(due_at => "Буцаах огноо өнөөдрөөс өмнө байж болохгүй.");
    }

    let loan = services::loans::issue(
        &library,
        input.book_copy_id,
        input.member_id,
        input.due_at,
        Some(&user),
        input.note.clone(),
    )
    .await?;

    let copy = BookCopy::find_or_fail(loan.book_copy_id).await?;
    let book = Book::find_or_fail(copy.book_id).await?;
    let member = Member::find_or_fail(loan.member_id).await?;

    toast::success(format!(
        "«{}» номыг {}-д зээлүүллээ. Буцаах хугацаа: {}.",
        book.title,
        member.name,
        ymd(&loan.due_at)
    ))?;

    if input.another {
        return Ok(redirect!(create).with_query([("member", member.id.to_string())]));
    }

    Ok(redirect!(index))
}
