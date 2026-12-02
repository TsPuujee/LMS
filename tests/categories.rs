mod support;

use app::models::{Book, Category};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn categories_are_listed_with_book_counts(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let category = create!(Category { name: "Түүх" }).await?;
    Book::factory()
        .for_(Book::category, &category)
        .count(2)
        .create()
        .await?;

    app.get("/categories")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("categories/Index")
        .first("categories", |row| {
            row.equals("name", "Түүх").equals("books_count", 2).etc()
        });

    Ok(())
}

#[laravel::test]
async fn categories_can_be_created_and_updated(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Яруу найраг"), ("description", "Шүлэг")])
        .await
        .assert_redirect_to("/categories");

    let category = Category::first_where(Category::name.eq("Яруу найраг"))
        .await?
        .expect("created");

    app.put(format!("/categories/{}", category.id))
        .acting_as(&user)
        .form([("name", "Яруу найраг"), ("description", "")])
        .await
        .assert_redirect_to("/categories");

    assert_eq!(Category::find_or_fail(category.id).await?.description, None);

    Ok(())
}

#[laravel::test]
async fn category_names_are_unique(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    create!(Category { name: "Түүх" }).await?;

    app.post("/categories")
        .acting_as(&user)
        .from("/categories")
        .form([("name", "Түүх")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn a_category_with_books_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = support::librarian().await?;
    let category = create!(Category { name: "Түүх" }).await?;
    Book::factory().for_(Book::category, &category).create().await?;
    let empty = create!(Category { name: "Хоосон" }).await?;

    app.delete(format!("/categories/{}", category.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.assert_model_exists(&category).await;

    app.delete(format!("/categories/{}", empty.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.assert_model_missing(&empty).await;

    Ok(())
}
