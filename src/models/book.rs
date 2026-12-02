use laravel::db::{self, Condition};
use laravel::model::{BelongsTo, Faker, HasMany, HasManyThrough, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{BookCopy, Category, CopyStatus, Loan};
use crate::support::like_pattern;

#[model]
pub struct Book {
    pub id: i64,
    pub category_id: i64,
    pub title: String,
    pub author: String,
    pub isbn: Option<String>,
    pub publisher: Option<String>,
    pub published_year: Option<i32>,
    pub language: Option<String>,
    pub pages: Option<i32>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[has_many]
    pub copies: HasMany<BookCopy>,
    #[has_many(filter = BookCopy::status.eq(CopyStatus::Available))]
    pub available_copies: HasMany<BookCopy>,
    #[has_many_through(Book::copies, BookCopy::loans)]
    pub loans: HasManyThrough<Loan>,
}

impl Book {
    /// Title, author, ISBN, or the inventory number of any copy.
    pub fn matching(term: &str) -> Condition {
        let pattern = like_pattern(term);
        let by_inventory = BookCopy::query()
            .filter(db::raw!("book_copies.inventory_no ILIKE {pattern}"))
            .select_column(BookCopy::book_id);

        db::raw!("books.title ILIKE {pattern}")
            | db::raw!("books.author ILIKE {pattern}")
            | db::raw!("books.isbn ILIKE {pattern}")
            | Book::id.is_in(by_inventory)
    }
}

#[factory(Book)]
pub struct BookFactory;

impl BookFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Book> {
        create!(Book {
            category: Category::factory(),
            title: fake.sentence(),
            author: fake.name(),
            isbn: format!("978{}", fake.unique().number(1_000_000_000_i64..=9_999_999_999)),
            publisher: fake.company(),
            published_year: fake.number(1950..=2026),
            language: "Монгол",
            pages: fake.number(50..=800),
        })
    }
}
