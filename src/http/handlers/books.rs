use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::config::Library;
use crate::http::resources::{BookCopyJson, LoanJson};
use crate::http::toast;
use crate::models::{Book, BookCopy, Category, CopyStatus, Loan};

#[laravel::input(fills = Book)]
#[validate(authenticated)]
pub struct BookInput {
    #[validate(required, exists(Category::id), label = "Ангилал")]
    pub category_id: i64,
    #[validate(required, max_length(255), label = "Номын нэр")]
    pub title: String,
    #[validate(required, max_length(255), label = "Зохиогч")]
    pub author: String,
    /// Normalized and checked in the handler, since "978-99973-0-123-4" is
    /// accepted and stored as "9789997301234".
    #[fill(skip)]
    pub isbn: Option<String>,
    #[validate(max_length(255), label = "Хэвлэлийн газар")]
    pub publisher: Option<String>,
    #[validate(min_value(1000), label = "Хэвлэгдсэн он")]
    pub published_year: Option<i32>,
    #[validate(max_length(50), label = "Хэл")]
    pub language: Option<String>,
    #[validate(min_value(1), max_value(65535), label = "Хуудасны тоо")]
    pub pages: Option<i32>,
    #[validate(max_length(5000), label = "Тайлбар")]
    pub description: Option<String>,
    /// Only used when creating: how many physical copies to register.
    #[fill(skip)]
    #[validate(min_value(0), max_value(50), label = "Хувийн тоо")]
    pub copies: Option<i64>,
}

#[laravel::query]
#[derive(Serialize)]
pub struct BookFilters {
    #[default]
    pub search: String,
    pub category: Option<i64>,
    #[default]
    pub availability: String,
}

#[derive(Serialize)]
struct CategoryOption {
    id: i64,
    name: String,
}

async fn category_options() -> laravel::Result<Vec<CategoryOption>> {
    let categories = Category::query().order_by(Category::name).get().await?;

    Ok(categories
        .into_iter()
        .map(|category| CategoryOption {
            id: category.id,
            name: category.name,
        })
        .collect())
}

/// Keep only digits and X, so "978-99973-0-123-4" becomes "9789997301234".
fn normalize_isbn(isbn: Option<&str>) -> Option<String> {
    let isbn: String = isbn?
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == 'x' || *c == 'X')
        .collect::<String>()
        .to_uppercase();

    (!isbn.is_empty()).then_some(isbn)
}

fn is_valid_isbn(isbn: &str) -> bool {
    let digits = isbn.chars().filter(char::is_ascii_digit).count();

    match isbn.len() {
        10 => digits == 9 && isbn.ends_with('X') || digits == 10,
        13 => digits == 13,
        _ => false,
    }
}

/// Checks the rules the declared validation can't express.
async fn check(input: &BookInput, isbn: Option<&str>, ignore: Option<i64>) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();

    if let Some(isbn) = isbn {
        if !is_valid_isbn(isbn) {
            errors.add("isbn", "ISBN нь 10 эсвэл 13 оронтой байх ёстой.");
        } else {
            let taken = Book::query()
                .filter(Book::isbn.eq(isbn))
                .filter(ignore.map(|id| Book::id.ne(id)))
                .exists()
                .await?;

            if taken {
                errors.add("isbn", "Энэ ISBN-тэй ном аль хэдийн бүртгэлтэй байна.");
            }
        }
    }

    if let Some(year) = input.published_year {
        let max = laravel::now().year() as i32 + 1;

        if year > max {
            errors.add("published_year", format!("Хэвлэгдсэн он {max}-аас их байж болохгүй."));
        }
    }

    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}

pub async fn index(Query(filters): Query<BookFilters>) -> laravel::Result<Page> {
    let search = filters.search.trim().to_owned();

    let books = Book::query()
        .with(Book::category)
        .with_count((Book::copies, Book::available_copies))
        .filter((!search.is_empty()).then(|| Book::matching(&search)))
        .filter(filters.category.map(|id| Book::category_id.eq(id)))
        .when(filters.availability == "available", |query| {
            query.has(Book::available_copies)
        })
        .when(filters.availability == "unavailable", |query| {
            query.doesnt_have(Book::available_copies)
        })
        .order_by(Book::title)
        .paginate(15)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "books/Index",
        props! {
            books,
            categories => category_options().await?,
            filters => &filters,
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "books/Form",
        props! { book => None::<Book>, categories => category_options().await? },
    ))
}

pub async fn store(Valid(input): Valid<BookInput>) -> laravel::Result<Redirect> {
    let isbn = normalize_isbn(input.isbn.as_deref());
    check(&input, isbn.as_deref(), None).await?;

    let library = Library::get();
    let today = library.today()?;
    let copies = input.copies.unwrap_or(0).max(0);

    let book = db::transaction(async |_| {
        let book = create!(Book { isbn, ..&input }).await?;

        for _ in 0..copies {
            let mut copy = create!(BookCopy {
                book: &book,
                status: CopyStatus::Available,
                acquired_at: today,
            })
            .await?;
            copy.number_if_missing().await?;
        }

        Ok(book)
    })
    .await?;

    toast::success(format!("«{}» ном бүртгэгдлээ.", book.title))?;

    Ok(redirect!(show, &book))
}

pub async fn show(mut book: Book) -> laravel::Result<Page> {
    let library = Library::get();
    let today = library.today()?;

    book.load(Book::category).await?;

    let copies = book
        .copies()
        .with(BookCopy::open_loan.with(Loan::member))
        .order_by(BookCopy::id)
        .get()
        .await?
        .iter()
        .map(|copy| BookCopyJson::new(copy, &library, today))
        .collect::<Vec<_>>();

    let loans = book
        .loans()
        .with((Loan::copy, Loan::member))
        .order_by(Loan::borrowed_at.desc())
        .order_by(Loan::id.desc())
        .limit(30)
        .get()
        .await?;

    Ok(inertia::render(
        "books/Show",
        props! {
            book,
            copies,
            loans => LoanJson::many(&loans, &library, today),
            statusOptions => CopyStatus::options(false),
        },
    ))
}

pub async fn edit(book: Book) -> laravel::Result<Page> {
    Ok(inertia::render(
        "books/Form",
        props! { book, categories => category_options().await? },
    ))
}

pub async fn update(mut book: Book, Valid(input): Valid<BookInput>) -> laravel::Result<Redirect> {
    let isbn = normalize_isbn(input.isbn.as_deref());
    check(&input, isbn.as_deref(), Some(book.id)).await?;

    update!(book { isbn, ..&input }).await?;

    toast::success("Номын мэдээлэл хадгалагдлаа.")?;

    Ok(redirect!(show, &book))
}

pub async fn destroy(book: Book) -> laravel::Result<Redirect> {
    if book.loans().exists().await? {
        toast::error("Зээлийн түүхтэй номыг устгах боломжгүй. Хувиудыг нь «Хасагдсан» төлөвт шилжүүлнэ үү.")?;

        return Ok(Redirect::back());
    }

    let title = book.title.clone();
    book.delete().await?;
    toast::success(format!("«{title}» ном устгагдлаа."))?;

    Ok(redirect!(index))
}
