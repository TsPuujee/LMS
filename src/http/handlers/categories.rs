use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::toast;
use crate::models::Category;

#[laravel::input(fills = Category)]
#[validate(authenticated)]
pub struct NewCategory {
    #[validate(required, max_length(255), unique(Category::name), label = "Нэр")]
    pub name: String,
    #[validate(max_length(2000), label = "Тайлбар")]
    pub description: Option<String>,
}

#[laravel::input(fills = Category)]
#[validate(authenticated)]
pub struct EditCategory {
    #[validate(required, max_length(255), unique(Category::name, ignore = route("category")), label = "Нэр")]
    pub name: String,
    #[validate(max_length(2000), label = "Тайлбар")]
    pub description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let categories = Category::query()
        .with_count(Category::books)
        .order_by(Category::name)
        .get()
        .await?;

    Ok(inertia::render("categories/Index", props! { categories }))
}

pub async fn store(Valid(input): Valid<NewCategory>) -> laravel::Result<Redirect> {
    let category = create!(Category { ..input }).await?;

    toast::success(format!("«{}» ангилал нэмэгдлээ.", category.name))?;

    Ok(redirect!(index))
}

pub async fn update(mut category: Category, Valid(input): Valid<EditCategory>) -> laravel::Result<Redirect> {
    update!(category { ..input }).await?;

    toast::success("Ангилал хадгалагдлаа.")?;

    Ok(redirect!(index))
}

pub async fn destroy(category: Category) -> laravel::Result<Redirect> {
    let books = category.books().count().await?;

    if books > 0 {
        toast::error(format!(
            "«{}» ангилалд {books} ном бүртгэлтэй тул устгах боломжгүй.",
            category.name
        ))?;

        return Ok(redirect!(index));
    }

    category.delete().await?;
    toast::success("Ангилал устгагдлаа.")?;

    Ok(redirect!(index))
}
