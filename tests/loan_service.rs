mod support;

use app::config::Library;
use app::models::{BookCopy, CopyStatus, Loan};
use app::services::loans;
use laravel::db;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

#[laravel::test]
async fn issuing_lends_an_available_copy(_app: Application) -> laravel::Result<()> {
    let library = Library::get();
    let member = support::member().await?;
    let copy = support::copy().await?;

    let loan = loans::issue(&library, copy.id, member.id, None, None, None).await?;

    assert!(loan.is_open());
    assert_eq!(loan.due_at, library.default_due_at()?);
    assert_eq!(BookCopy::find_or_fail(copy.id).await?.status, CopyStatus::Borrowed);

    Ok(())
}

#[laravel::test]
async fn issuing_uses_the_given_due_date(_app: Application) -> laravel::Result<()> {
    let library = Library::get();
    let due = library.today()?.plus(3.days());

    let loan = loans::issue(
        &library,
        support::copy().await?.id,
        support::member().await?.id,
        Some(due),
        None,
        None,
    )
    .await?;

    assert_eq!(loan.due_at, due);

    Ok(())
}

#[laravel::test]
async fn unavailable_copies_cannot_be_lent(_app: Application) -> laravel::Result<()> {
    let library = Library::get();
    let member = support::member().await?;

    for status in [
        CopyStatus::Borrowed,
        CopyStatus::Lost,
        CopyStatus::Damaged,
        CopyStatus::Withdrawn,
    ] {
        let copy = BookCopy::factory().status(status).create().await?;
        assert!(
            loans::issue(&library, copy.id, member.id, None, None, None)
                .await
                .is_err()
        );
    }

    Ok(())
}

#[laravel::test]
async fn inactive_members_cannot_borrow(_app: Application) -> laravel::Result<()> {
    let library = Library::get();
    let member = app::models::Member::factory().inactive().create().await?;

    assert!(
        loans::issue(&library, support::copy().await?.id, member.id, None, None, None)
            .await
            .is_err()
    );

    Ok(())
}

#[laravel::test]
async fn the_active_loan_limit_holds(_app: Application) -> laravel::Result<()> {
    let library = Library::get();
    let member = support::member().await?;

    for _ in 0..library.max_active_loans {
        support::lend(&member).await?;
    }

    assert!(
        loans::issue(&library, support::copy().await?.id, member.id, None, None, None)
            .await
            .is_err()
    );

    // Returning one frees a slot.
    let open = Loan::first_where(Loan::member_id.eq(member.id)).await?.unwrap();
    loans::return_copy(open.id, None, CopyStatus::Available, None).await?;
    loans::issue(&library, support::copy().await?.id, member.id, None, None, None).await?;

    Ok(())
}

#[laravel::test]
async fn returning_frees_the_copy(_app: Application) -> laravel::Result<()> {
    let loan = support::lend(&support::member().await?).await?;

    let returned = loans::return_copy(loan.id, None, CopyStatus::Available, Some("  ".into())).await?;

    assert!(!returned.is_open());
    assert_eq!(returned.note, None);
    assert!(BookCopy::find_or_fail(loan.book_copy_id).await?.is_available());

    Ok(())
}

#[laravel::test]
async fn a_loan_cannot_be_returned_twice(_app: Application) -> laravel::Result<()> {
    let loan = support::lend(&support::member().await?).await?;
    loans::return_copy(loan.id, None, CopyStatus::Available, None).await?;

    assert!(
        loans::return_copy(loan.id, None, CopyStatus::Available, None)
            .await
            .is_err()
    );
    assert!(
        loans::return_copy(loan.id, None, CopyStatus::Borrowed, None)
            .await
            .is_err()
    );

    Ok(())
}

#[laravel::test]
async fn renewing_extends_from_the_due_date(_app: Application) -> laravel::Result<()> {
    let library = Library::get();
    let loan = support::lend(&support::member().await?).await?;

    let renewed = loans::renew(&library, loan.id, None).await?;

    assert_eq!(renewed.due_at, loan.due_at.plus(library.renew_days.days()));
    assert_eq!(renewed.renewals, 1);

    Ok(())
}

#[laravel::test]
async fn renewing_an_overdue_loan_extends_from_today(_app: Application) -> laravel::Result<()> {
    let library = Library::get();
    let mut loan = support::lend(&support::member().await?).await?;
    update!(loan {
        due_at: library.today()?.minus(10.days())
    })
    .await?;

    let renewed = loans::renew(&library, loan.id, Some(3)).await?;

    assert_eq!(renewed.due_at, library.today()?.plus(3.days()));

    Ok(())
}

#[laravel::test]
async fn overdue_is_counted_in_days(_app: Application) -> laravel::Result<()> {
    let library = Library::get();
    let today = library.today()?;
    let mut loan = support::lend(&support::member().await?).await?;
    update!(loan {
        due_at: today.minus(4.days())
    })
    .await?;

    assert!(loan.is_overdue_on(today));
    assert_eq!(loan.days_overdue_on(today), 4);
    assert_eq!(Loan::query().filter(Loan::overdue(today)).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_database_allows_one_open_loan_per_copy(_app: Application) -> laravel::Result<()> {
    let loan = support::lend(&support::member().await?).await?;
    let other = support::member().await?;
    let (copy, member) = (loan.book_copy_id, other.id);

    let duplicate = db::query!(
        "INSERT INTO loans (book_copy_id, member_id, borrowed_at, due_at, renewals, created_at, updated_at)
         VALUES ({copy}, {member}, now(), current_date, 0, now(), now())"
    )
    .statement()
    .await;
    assert!(duplicate.is_err());

    // A returned loan doesn't block the copy.
    loans::return_copy(loan.id, None, CopyStatus::Available, None).await?;
    loans::issue(&Library::get(), copy, member, None, None, None).await?;

    Ok(())
}

#[laravel::test]
async fn the_library_day_follows_its_timezone(app: Application) -> laravel::Result<()> {
    let library = Library::get();

    // 20:00 UTC is already the next morning in Ulaanbaatar (UTC+8).
    app.travel_to("2026-12-01T20:00:00Z".parse::<laravel::time::Timestamp>()?);

    assert_eq!(laravel::time::today().to_string(), "2026-12-01");
    assert_eq!(library.today()?.to_string(), "2026-12-02");

    Ok(())
}
