mod support;

use app::models::{Book, BookCopy, Category, CopyStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn books_list_available_and_total_copies(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let book = Book::factory().create().await?;
    support::copy_of(&book).await?;
    let member = support::member().await?;
    let copy = support::copy_of(&book).await?;
    app::services::loans::issue(&app::config::Library::get(), copy.id, member.id, None, None, None).await?;

    app.get("/books")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("books/Index")
        .has("books.links")
        .equals("books.total", 1)
        .first("books.data", |row| {
            row.equals("copies_count", 2).equals("available_copies_count", 1).etc()
        });

    Ok(())
}

#[laravel::test]
async fn books_can_be_searched_and_filtered(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let history = create!(Category { name: "Түүх" }).await?;
    create!(Book::factory() { title: "Монголын нууц товчоо", category: &history }).await?;
    let other = create!(Book::factory() { title: "Алхимич" }).await?;
    let copy = support::copy_of(&other).await?;

    // Case-insensitive Cyrillic search, including copy inventory numbers.
    app.get("/books?search=нууц")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("books.total", 1)
        .equals("filters.search", "нууц");

    app.get(format!(
        "/books?search={}",
        copy.inventory_no.as_deref().unwrap().to_lowercase()
    ))
    .acting_as(&user)
    .await
    .assert_inertia()
    .equals("books.total", 1);

    app.get(format!("/books?category={}", history.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("books.total", 1);

    app.get("/books?availability=available")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("books.total", 1)
        .equals("books.data.0.title", "Алхимич");

    app.get("/books?availability=unavailable")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("books.total", 1);

    Ok(())
}

#[laravel::test]
async fn a_book_can_be_created_with_copies(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let category = Category::factory().create().await?;
    let category_id = category.id.to_string();

    app.post("/books")
        .acting_as(&user)
        .form([
            ("category_id", category_id.as_str()),
            ("title", "Тунгалаг Тамир"),
            ("author", "Ч. Лодойдамба"),
            ("isbn", "978-99973-0-123-4"),
            ("published_year", "1962"),
            ("copies", "3"),
        ])
        .await
        .assert_redirect();

    let book = Book::first_where(Book::title.eq("Тунгалаг Тамир"))
        .await?
        .expect("created");
    assert_eq!(book.isbn.as_deref(), Some("9789997301234"));

    let copies = BookCopy::query().filter(BookCopy::book_id.eq(book.id)).get().await?;
    assert_eq!(copies.len(), 3);
    assert!(
        copies
            .iter()
            .all(|copy| copy.inventory_no.as_deref().is_some_and(|no| no.starts_with("INV-")))
    );
    assert!(copies.iter().all(|copy| copy.acquired_at.is_some()));

    Ok(())
}

#[laravel::test]
async fn a_book_accepts_json_with_numbers_as_text(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let category = Category::factory().create().await?;

    // Inertia's useForm sends JSON, and the category select sends its id as text.
    app.post("/books")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("content-type", "application/json")
        .body(
            json!({
                "category_id": category.id.to_string(),
                "title": "JSON ном",
                "author": "Зохиогч",
                "isbn": "",
                "published_year": "2001",
                "pages": 120,
                "copies": 1,
            })
            .to_string(),
        )
        .await
        .assert_redirect();

    let book = Book::first_where(Book::title.eq("JSON ном")).await?.expect("created");
    assert_eq!(book.isbn, None);
    assert_eq!(book.published_year, Some(2001));

    Ok(())
}

#[laravel::test]
async fn book_input_is_validated(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let existing = create!(Book::factory() { isbn: "9789997301234" }).await?;
    let category_id = existing.category_id.to_string();

    app.post("/books")
        .acting_as(&user)
        .from("/books/create")
        .form([
            ("category_id", "999999"),
            ("title", ""),
            ("author", "Зохиогч"),
            ("isbn", "123"),
            ("copies", "99"),
        ])
        .await
        .assert_redirect_back_with_errors(&["category_id", "title", "copies"]);

    app.post("/books")
        .acting_as(&user)
        .from("/books/create")
        .form([
            ("category_id", category_id.as_str()),
            ("title", "Ном"),
            ("author", "Зохиогч"),
            ("isbn", "123"),
        ])
        .await
        .assert_invalid_messages(&[("isbn", "10 эсвэл 13")]);

    app.post("/books")
        .acting_as(&user)
        .from("/books/create")
        .form([
            ("category_id", category_id.as_str()),
            ("title", "Ном"),
            ("author", "Зохиогч"),
            ("isbn", "978 9997 30123 4"),
        ])
        .await
        .assert_invalid(&["isbn"]);

    Ok(())
}

#[laravel::test]
async fn the_book_page_shows_copies_and_who_has_them(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let book = Book::factory().create().await?;
    let copy = support::copy_of(&book).await?;
    let member = support::member().await?;
    app::services::loans::issue(&app::config::Library::get(), copy.id, member.id, None, None, None).await?;

    app.get(format!("/books/{}", book.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("books/Show")
        .has("book.category.name")
        .has_count("statusOptions", 5)
        .equals("copies.0.status", "borrowed")
        .equals("copies.0.open_loan.member.name", member.name.as_str())
        .has("copies.0.open_loan.due_at")
        .equals("loans.0.member.name", member.name.as_str())
        .equals("loans.0.copy.inventory_no", copy.inventory_no.as_deref().unwrap());

    Ok(())
}

#[laravel::test]
async fn a_book_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let book = Book::factory().create().await?;
    let category_id = book.category_id.to_string();
    let isbn = book.isbn.clone().unwrap();

    app.put(format!("/books/{}", book.id))
        .acting_as(&user)
        .form([
            ("category_id", category_id.as_str()),
            ("title", "Шинэ гарчиг"),
            ("author", "Зохиогч"),
            ("isbn", isbn.as_str()),
        ])
        .await
        .assert_redirect_to(format!("/books/{}", book.id));

    assert_eq!(Book::find_or_fail(book.id).await?.title, "Шинэ гарчиг");

    Ok(())
}

#[laravel::test]
async fn books_without_loans_can_be_deleted_with_their_copies(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let book = Book::factory().create().await?;
    let copy = support::copy_of(&book).await?;

    app.delete(format!("/books/{}", book.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/books");

    app.assert_model_missing(&book).await;
    app.assert_model_missing(&copy).await;

    Ok(())
}

#[laravel::test]
async fn books_with_loan_history_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let book = Book::factory().create().await?;
    let copy = support::copy_of(&book).await?;
    let member = support::member().await?;
    app::services::loans::issue(&app::config::Library::get(), copy.id, member.id, None, None, None).await?;

    app.delete(format!("/books/{}", book.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.assert_model_exists(&book).await;

    Ok(())
}

#[laravel::test]
async fn several_copies_can_be_added_at_once(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let book = Book::factory().create().await?;

    app.post(format!("/books/{}/copies", book.id))
        .acting_as(&user)
        .form([("shelf", "А-1"), ("quantity", "4")])
        .await
        .assert_redirect_to(format!("/books/{}", book.id));

    let copies = BookCopy::query().filter(BookCopy::book_id.eq(book.id)).get().await?;
    assert_eq!(copies.len(), 4);
    assert!(copies.iter().all(|copy| copy.shelf.as_deref() == Some("А-1")));

    Ok(())
}

#[laravel::test]
async fn a_custom_inventory_number_adds_one_copy(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let book = Book::factory().create().await?;

    app.post(format!("/books/{}/copies", book.id))
        .acting_as(&user)
        .from(&format!("/books/{}", book.id))
        .form([("inventory_no", "ABC-1"), ("quantity", "3")])
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    app.post(format!("/books/{}/copies", book.id))
        .acting_as(&user)
        .form([("inventory_no", "ABC-1")])
        .await
        .assert_redirect();

    app.assert_database_has("book_copies", json!({ "book_id": book.id, "inventory_no": "ABC-1" }))
        .await;
    app.assert_database_count("book_copies", 1).await;

    Ok(())
}

#[laravel::test]
async fn borrowed_status_cannot_be_set_or_cleared_by_hand(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let copy = support::copy().await?;

    app.put(format!("/copies/{}", copy.id))
        .acting_as(&user)
        .from("/books")
        .form([("status", "borrowed")])
        .await
        .assert_redirect_back_with_errors(&["status"]);

    app.put(format!("/copies/{}", copy.id))
        .acting_as(&user)
        .form([("status", "damaged"), ("shelf", "Б-2")])
        .await
        .assert_redirect();

    let updated = BookCopy::find_or_fail(copy.id).await?;
    assert_eq!(updated.status, CopyStatus::Damaged);
    assert_eq!(updated.inventory_no, copy.inventory_no);

    let member = support::member().await?;
    let lent = support::copy().await?;
    app::services::loans::issue(&app::config::Library::get(), lent.id, member.id, None, None, None).await?;

    app.put(format!("/copies/{}", lent.id))
        .acting_as(&user)
        .from("/books")
        .form([("status", "available")])
        .await
        .assert_redirect_back_with_errors(&["status"]);

    Ok(())
}

#[laravel::test]
async fn copies_with_loans_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let member = support::member().await?;
    let loan = support::lend(&member).await?;
    let free = support::copy().await?;

    app.delete(format!("/copies/{}", loan.book_copy_id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.assert_database_has("book_copies", json!({ "id": loan.book_copy_id }))
        .await;

    app.delete(format!("/copies/{}", free.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.assert_model_missing(&free).await;

    Ok(())
}
