use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::config::Library;
use crate::http::handlers::books;
use crate::http::toast;
use crate::models::{Book, BookCopy, CopyStatus};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCopy {
    #[validate(max_length(50), unique(BookCopy::inventory_no), label = "Бүртгэлийн дугаар")]
    pub inventory_no: Option<String>,
    #[validate(max_length(50), label = "Тавиур")]
    pub shelf: Option<String>,
    #[validate(label = "Бүртгэсэн огноо")]
    pub acquired_at: Option<Date>,
    #[validate(max_length(255), label = "Тэмдэглэл")]
    pub note: Option<String>,
    #[validate(min_value(1), max_value(50), label = "Тоо")]
    pub quantity: Option<i64>,
}

#[laravel::input(fills = BookCopy)]
#[validate(authenticated)]
pub struct UpdateCopy {
    #[validate(
        max_length(50),
        unique(BookCopy::inventory_no, ignore = route("book_copy")),
        label = "Бүртгэлийн дугаар"
    )]
    pub inventory_no: Option<String>,
    #[validate(max_length(50), label = "Тавиур")]
    pub shelf: Option<String>,
    #[validate(label = "Бүртгэсэн огноо")]
    pub acquired_at: Option<Date>,
    #[validate(max_length(255), label = "Тэмдэглэл")]
    pub note: Option<String>,
    #[validate(required, label = "Төлөв")]
    pub status: CopyStatus,
}

pub async fn store(book: Book, Valid(input): Valid<StoreCopy>) -> laravel::Result<Redirect> {
    let quantity = input.quantity.unwrap_or(1).max(1);

    if input.inventory_no.is_some() && quantity > 1 {
        invalid!(quantity => "Бүртгэлийн дугаар оруулсан үед нэг л хувь нэмнэ. Олон хувь нэмэх бол дугаарыг хоосон орхино уу.");
    }

    let acquired_at = match input.acquired_at {
        Some(date) => date,
        None => Library::get().today()?,
    };

    db::transaction(async |_| {
        for _ in 0..quantity {
            let mut copy = create!(BookCopy {
                book: &book,
                status: CopyStatus::Available,
                inventory_no: input.inventory_no.clone(),
                shelf: input.shelf.clone(),
                acquired_at,
                note: input.note.clone(),
            })
            .await?;
            copy.number_if_missing().await?;
        }

        Ok(())
    })
    .await?;

    toast::success(if quantity == 1 {
        "Шинэ хувь нэмэгдлээ.".to_owned()
    } else {
        format!("{quantity} хувь нэмэгдлээ.")
    })?;

    Ok(redirect!(books::show, &book))
}

pub async fn update(mut book_copy: BookCopy, Valid(input): Valid<UpdateCopy>) -> laravel::Result<Redirect> {
    let borrowed = CopyStatus::Borrowed;

    if book_copy.status == borrowed && input.status != borrowed {
        invalid!(status => "Зээлсэн хувийн төлөвийг зөвхөн «Буцаах» үйлдлээр өөрчилнө.");
    }

    if book_copy.status != borrowed && input.status == borrowed {
        invalid!(status => "«Зээлсэн» төлөвийг зөвхөн зээл олгох үед автоматаар тавина.");
    }

    update!(book_copy { ..input }).await?;
    book_copy.number_if_missing().await?;

    toast::success(format!(
        "«{}» хувь хадгалагдлаа.",
        book_copy.inventory_no.as_deref().unwrap_or_default()
    ))?;

    Ok(redirect!(books::show, book_copy.book_id))
}

pub async fn destroy(book_copy: BookCopy) -> laravel::Result<Redirect> {
    let book_id = book_copy.book_id;

    if book_copy.loans().exists().await? {
        toast::error("Зээлийн түүхтэй хувийг устгах боломжгүй. «Хасагдсан» төлөвт шилжүүлнэ үү.")?;

        return Ok(redirect!(books::show, book_id));
    }

    let number = book_copy.inventory_no.clone().unwrap_or_default();
    book_copy.delete().await?;
    toast::success(format!("«{number}» хувь устгагдлаа."))?;

    Ok(redirect!(books::show, book_id))
}
