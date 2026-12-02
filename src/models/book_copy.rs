use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Book, CopyStatus, Loan};

/// One physical copy of a book.
#[model]
pub struct BookCopy {
    pub id: i64,
    pub book_id: i64,
    pub inventory_no: Option<String>,
    #[default]
    pub status: CopyStatus,
    pub shelf: Option<String>,
    pub acquired_at: Option<Date>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub book: BelongsTo<Book>,
    #[has_many]
    pub loans: HasMany<Loan>,
    #[has_one(filter = Loan::returned_at.is_null())]
    pub open_loan: HasOne<Option<Loan>>,
}

impl BookCopy {
    pub fn is_available(&self) -> bool {
        self.status == CopyStatus::Available
    }

    /// Give a copy created without an inventory number one based on its ID.
    pub async fn number_if_missing(&mut self) -> laravel::Result<()> {
        if self.inventory_no.as_deref().unwrap_or("").is_empty() {
            let number = format!("INV-{:06}", self.id);
            update!(self { inventory_no: number }).quietly().await?;
        }

        Ok(())
    }
}

#[factory(BookCopy)]
pub struct BookCopyFactory;

impl BookCopyFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<BookCopy> {
        create!(BookCopy {
            book: Book::factory(),
            status: CopyStatus::Available,
        })
    }

    pub fn status(self, status: CopyStatus) -> Self {
        self.state(move |copy, _| copy.status(status))
    }
}
