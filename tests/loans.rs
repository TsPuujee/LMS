mod support;

use app::models::{BookCopy, CopyStatus, Loan};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

#[laravel::test]
async fn the_loan_list_shows_who_has_each_copy(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    support::lend(&member).await?;

    app.get("/loans")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("loans/Index")
        .equals("counts.open", 1)
        .equals("renewDays", 7)
        .has_count("returnStatusOptions", 4)
        .equals("loans.data.0.member.name", member.name.as_str())
        .has("loans.data.0.copy.book.title")
        .equals("loans.data.0.is_overdue", false)
        .satisfies("loans.data.0.borrowed_at", |at: String| at.len() == 16)
        .satisfies("loans.data.0.due_at", |at: String| at.len() == 10);

    Ok(())
}

#[laravel::test]
async fn the_overdue_filter_and_search_work(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    let other = support::member().await?;
    support::lend(&other).await?;
    let mut overdue = support::lend(&member).await?;
    update!(overdue {
        due_at: laravel::time::today().minus(3.days())
    })
    .await?;

    app.get("/loans?status=overdue")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("loans.total", 1)
        .equals("loans.data.0.is_overdue", true)
        .satisfies("loans.data.0.days_overdue", |days: i64| days >= 2);

    let number = member.member_no.clone().unwrap().to_lowercase();
    app.get(format!("/loans?search={number}"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("loans.total", 1)
        .equals("loans.data.0.member_id", member.id);

    Ok(())
}

#[laravel::test]
async fn librarians_can_issue_a_loan(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    let copy = support::copy().await?;
    let (member_id, copy_id) = (member.id.to_string(), copy.id.to_string());

    app.post("/loans")
        .acting_as(&user)
        .form([
            ("member_id", member_id.as_str()),
            ("book_copy_id", copy_id.as_str()),
            ("note", "Шинэ"),
        ])
        .await
        .assert_redirect_to("/loans");

    let loan = Loan::first_where(Loan::book_copy_id.eq(copy.id))
        .await?
        .expect("issued");
    assert_eq!(loan.member_id, member.id);
    assert_eq!(loan.issued_by, Some(user.id));
    assert_eq!(BookCopy::find_or_fail(copy.id).await?.status, CopyStatus::Borrowed);

    Ok(())
}

#[laravel::test]
async fn issuing_another_returns_to_the_form_for_the_same_member(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    let copy = support::copy().await?;
    let (member_id, copy_id) = (member.id.to_string(), copy.id.to_string());

    app.post("/loans")
        .acting_as(&user)
        .form([
            ("member_id", member_id.as_str()),
            ("book_copy_id", copy_id.as_str()),
            ("another", "1"),
        ])
        .await
        .assert_redirect_contains(&format!("/loans/create?member={}", member.id));

    Ok(())
}

#[laravel::test]
async fn a_borrowed_copy_cannot_be_issued_again(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let loan = support::lend(&support::member().await?).await?;
    let member = support::member().await?;
    let (member_id, copy_id) = (member.id.to_string(), loan.book_copy_id.to_string());

    app.post("/loans")
        .acting_as(&user)
        .from("/loans/create")
        .form([("member_id", member_id.as_str()), ("book_copy_id", copy_id.as_str())])
        .await
        .assert_redirect_back_with_errors(&["book_copy_id"]);

    Ok(())
}

#[laravel::test]
async fn a_due_date_in_the_past_is_rejected(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    let copy = support::copy().await?;
    let (member_id, copy_id) = (member.id.to_string(), copy.id.to_string());

    app.post("/loans")
        .acting_as(&user)
        .from("/loans/create")
        .form([
            ("member_id", member_id.as_str()),
            ("book_copy_id", copy_id.as_str()),
            ("due_at", "2020-01-01"),
        ])
        .await
        .assert_redirect_back_with_errors(&["due_at"]);

    Ok(())
}

#[laravel::test]
async fn a_copy_can_be_returned_damaged(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let loan = support::lend(&support::member().await?).await?;

    app.post(format!("/loans/{}/return", loan.id))
        .acting_as(&user)
        .from("/loans")
        .form([("status", "damaged"), ("note", "Хуудас урагдсан")])
        .await
        .assert_redirect_back_without_errors();

    let loan = Loan::find_or_fail(loan.id).await?;
    assert!(loan.returned_at.is_some());
    assert_eq!(loan.returned_by, Some(user.id));
    assert_eq!(loan.note.as_deref(), Some("Хуудас урагдсан"));
    assert_eq!(
        BookCopy::find_or_fail(loan.book_copy_id).await?.status,
        CopyStatus::Damaged
    );

    Ok(())
}

#[laravel::test]
async fn a_copy_cannot_be_returned_as_borrowed(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let loan = support::lend(&support::member().await?).await?;

    app.post(format!("/loans/{}/return", loan.id))
        .acting_as(&user)
        .from("/loans")
        .form([("status", "borrowed")])
        .await
        .assert_redirect_back_with_errors(&["status"]);

    Ok(())
}

#[laravel::test]
async fn a_loan_can_be_renewed(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let loan = support::lend(&support::member().await?).await?;

    app.post(format!("/loans/{}/renew", loan.id))
        .acting_as(&user)
        .from("/loans")
        .form([("days", "5")])
        .await
        .assert_redirect_back_without_errors();

    let renewed = Loan::find_or_fail(loan.id).await?;
    assert_eq!(renewed.due_at, loan.due_at.plus(5.days()));
    assert_eq!(renewed.renewals, 1);

    Ok(())
}

#[laravel::test]
async fn the_history_shows_open_and_returned_loans(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    support::lend(&member).await?;
    let returned = support::lend(&member).await?;
    app::services::loans::return_copy(returned.id, Some(&user), CopyStatus::Available, None).await?;

    app.get("/loans/history")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("loans/History")
        .equals("loans.total", 2);

    app.get("/loans/history?status=returned")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("loans.total", 1)
        .equals("loans.data.0.receiver.name", user.name.as_str());

    let today = app::config::library::ymd(&app::config::Library::get().today()?);
    app.get(format!("/loans/history?from={today}&to={today}"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("loans.total", 2);

    Ok(())
}

#[laravel::test]
async fn the_create_page_preselects_member_and_copy(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    let copy = support::copy().await?;

    app.get(format!("/loans/create?member={}&copy={}", member.id, copy.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("loans/Create")
        .equals("member.id", member.id)
        .equals("member.open_loans_count", 0)
        .equals("copy.id", copy.id)
        .has("copy.book.title")
        .equals("loanDays", 14)
        .has("defaultDueAt");

    Ok(())
}

#[laravel::test]
async fn lookups_return_json(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    let copy = support::copy().await?;
    let number = member.member_no.clone().unwrap().to_lowercase();
    let inventory = copy.inventory_no.clone().unwrap();

    app.get(format!("/lookup/members?q={number}"))
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json(json!([{ "id": member.id, "open_loans_count": 0, "is_active": true }]));

    app.get(format!("/lookup/copies?q={inventory}"))
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json(json!([{ "id": copy.id, "status": "available" }]))
        .assert_json_path(
            "0.book.title",
            json!(app::models::Book::find_or_fail(copy.book_id).await?.title),
        );

    Ok(())
}
