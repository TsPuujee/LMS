mod support;

use app::models::Member;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

#[laravel::test]
async fn members_get_a_card_number_automatically(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;

    app.post("/members")
        .acting_as(&user)
        .form([("name", "Б. Болд"), ("phone", "99112233"), ("is_active", "1")])
        .await
        .assert_redirect();

    let member = Member::first_where(Member::name.eq("Б. Болд")).await?.expect("created");
    assert_eq!(member.member_no, Some(format!("M-{:05}", member.id)));
    assert!(member.is_active);

    Ok(())
}

#[laravel::test]
async fn member_input_is_validated(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let existing = support::member().await?;
    let number = existing.member_no.clone().unwrap();

    app.post("/members")
        .acting_as(&user)
        .from("/members/create")
        .form([("name", ""), ("email", "not-an-email"), ("member_no", number.as_str())])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "member_no"]);

    Ok(())
}

#[laravel::test]
async fn the_list_shows_open_and_overdue_counts(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    support::lend(&member).await?;
    let mut overdue = support::lend(&member).await?;
    update!(overdue {
        due_at: laravel::time::today().minus(30.days())
    })
    .await?;

    app.get("/members")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("members/Index")
        .first("members.data", |row| {
            row.equals("open_loans_count", 2).equals("overdue_loans_count", 1).etc()
        });

    app.get("/members?status=overdue")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("members.total", 1);

    Ok(())
}

#[laravel::test]
async fn the_member_page_shows_current_loans_and_history(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    support::lend(&member).await?;
    let returned = support::lend(&member).await?;
    app::services::loans::return_copy(returned.id, None, app::models::CopyStatus::Available, None).await?;

    app.get(format!("/members/{}", member.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("members/Show")
        .has_count("openLoans", 1)
        .has_count("history", 1)
        .has("openLoans.0.copy.book.title")
        .equals("maxActiveLoans", 5);

    Ok(())
}

#[laravel::test]
async fn members_can_be_deactivated(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;

    app.put(format!("/members/{}", member.id))
        .acting_as(&user)
        .form([("name", member.name.as_str())])
        .await
        .assert_redirect();

    assert!(!Member::find_or_fail(member.id).await?.is_active);

    Ok(())
}

#[laravel::test]
async fn members_with_loan_history_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    support::lend(&member).await?;
    let fresh = support::member().await?;

    app.delete(format!("/members/{}", member.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.assert_model_exists(&member).await;

    app.delete(format!("/members/{}", fresh.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/members");
    app.assert_model_missing(&fresh).await;

    Ok(())
}
