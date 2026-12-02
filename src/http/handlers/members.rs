use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::config::Library;
use crate::http::resources::{LoanJson, MemberListItem};
use crate::http::toast;
use crate::models::{BookCopy, Loan, Member};

#[laravel::input(fills = Member)]
#[validate(authenticated)]
pub struct NewMember {
    #[validate(max_length(50), unique(Member::member_no), label = "Үнэмлэхний дугаар")]
    pub member_no: Option<String>,
    #[validate(required, max_length(255), label = "Овог нэр")]
    pub name: String,
    #[validate(max_length(30), label = "Утас")]
    pub phone: Option<String>,
    #[validate(email, max_length(255), label = "И-мэйл")]
    pub email: Option<String>,
    #[validate(max_length(255), label = "Хаяг")]
    pub address: Option<String>,
    #[validate(max_length(255), label = "Тэмдэглэл")]
    pub note: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input(fills = Member)]
#[validate(authenticated)]
pub struct EditMember {
    #[validate(
        max_length(50),
        unique(Member::member_no, ignore = route("member")),
        label = "Үнэмлэхний дугаар"
    )]
    pub member_no: Option<String>,
    #[validate(required, max_length(255), label = "Овог нэр")]
    pub name: String,
    #[validate(max_length(30), label = "Утас")]
    pub phone: Option<String>,
    #[validate(email, max_length(255), label = "И-мэйл")]
    pub email: Option<String>,
    #[validate(max_length(255), label = "Хаяг")]
    pub address: Option<String>,
    #[validate(max_length(255), label = "Тэмдэглэл")]
    pub note: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::query]
#[derive(Serialize)]
pub struct MemberFilters {
    #[default]
    pub search: String,
    #[default]
    pub status: String,
}

pub async fn index(Query(filters): Query<MemberFilters>) -> laravel::Result<Page> {
    let today = Library::get().today()?;
    let search = filters.search.trim().to_owned();

    let members = Member::query()
        .with_count(Member::open_loans)
        .with_count(Member::loans.query(|loans| loans.filter(Loan::overdue(today))))
        .filter((!search.is_empty()).then(|| Member::matching(&search)))
        .when(filters.status == "active", |query| {
            query.filter(Member::is_active.eq(true))
        })
        .when(filters.status == "inactive", |query| {
            query.filter(Member::is_active.eq(false))
        })
        .when(filters.status == "borrowing", |query| query.has(Member::open_loans))
        .when(filters.status == "overdue", |query| {
            query.has_where(Member::open_loans, Loan::due_at.lt(today))
        })
        .order_by(Member::name)
        .paginate(15)
        .await?
        .with_query_string()
        .map(MemberListItem::from);

    Ok(inertia::render(
        "members/Index",
        props! { members, filters => &filters },
    ))
}

pub async fn create() -> Page {
    inertia::render("members/Form", props! { member => None::<Member> })
}

pub async fn store(Valid(input): Valid<NewMember>) -> laravel::Result<Redirect> {
    let mut member = create!(Member { ..input }).await?;
    member.number_if_missing().await?;

    toast::success(format!("{} уншигч бүртгэгдлээ.", member.name))?;

    Ok(redirect!(show, &member))
}

pub async fn show(member: Member) -> laravel::Result<Page> {
    let library = Library::get();
    let today = library.today()?;

    let open_loans = member
        .open_loans()
        .with(Loan::copy.with(BookCopy::book))
        .order_by(Loan::due_at)
        .get()
        .await?;

    let history = member
        .loans()
        .filter(Loan::returned())
        .with(Loan::copy.with(BookCopy::book))
        .order_by(Loan::returned_at.desc())
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render(
        "members/Show",
        props! {
            member,
            openLoans => LoanJson::many(&open_loans, &library, today),
            history => LoanJson::many(&history, &library, today),
            maxActiveLoans => library.max_active_loans,
        },
    ))
}

pub async fn edit(member: Member) -> Page {
    inertia::render("members/Form", props! { member })
}

pub async fn update(mut member: Member, Valid(input): Valid<EditMember>) -> laravel::Result<Redirect> {
    update!(member { ..input }).await?;
    member.number_if_missing().await?;

    toast::success("Уншигчийн мэдээлэл хадгалагдлаа.")?;

    Ok(redirect!(show, &member))
}

pub async fn destroy(member: Member) -> laravel::Result<Redirect> {
    if member.loans().exists().await? {
        toast::error("Зээлийн түүхтэй уншигчийг устгах боломжгүй. Оронд нь идэвхгүй болгоно уу.")?;

        return Ok(Redirect::back());
    }

    let name = member.name.clone();
    member.delete().await?;
    toast::success(format!("{name} уншигч устгагдлаа."))?;

    Ok(redirect!(index))
}
