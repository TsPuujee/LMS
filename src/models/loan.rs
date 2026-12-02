use laravel::db::{self, Condition};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::models::{Book, BookCopy, Member, User};
use crate::support::like_pattern;

/// One copy lent to one member. A loan is open until `returned_at` is set.
#[model]
pub struct Loan {
    pub id: i64,
    pub book_copy_id: i64,
    pub member_id: i64,
    pub issued_by: Option<i64>,
    pub returned_by: Option<i64>,
    pub borrowed_at: Timestamp,
    pub due_at: Date,
    pub returned_at: Option<Timestamp>,
    #[default]
    pub renewals: i32,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "book_copy_id")]
    pub copy: BelongsTo<BookCopy>,
    #[belongs_to]
    pub member: BelongsTo<Member>,
    #[belongs_to(foreign_key = "issued_by")]
    pub issuer: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "returned_by")]
    pub receiver: BelongsTo<Option<User>>,
}

impl Loan {
    pub fn is_open(&self) -> bool {
        self.returned_at.is_none()
    }

    pub fn is_overdue_on(&self, today: Date) -> bool {
        self.is_open() && self.due_at < today
    }

    pub fn days_overdue_on(&self, today: Date) -> i64 {
        if self.is_overdue_on(today) {
            self.due_at.diff_in_days(&today)
        } else {
            0
        }
    }

    pub fn open() -> Condition {
        Loan::returned_at.is_null()
    }

    pub fn returned() -> Condition {
        Loan::returned_at.is_not_null()
    }

    pub fn overdue(today: Date) -> Condition {
        Loan::returned_at.is_null() & Loan::due_at.lt(today)
    }

    pub fn due_soon(today: Date, days: i64) -> Condition {
        Loan::returned_at.is_null() & Loan::due_at.between(today, today.plus(days.days()))
    }

    /// Copy inventory number, book title or author, or member name, card
    /// number, or phone.
    pub fn matching(term: &str) -> Condition {
        let pattern = like_pattern(term);
        let books = Book::query()
            .filter(db::raw!("books.title ILIKE {pattern}") | db::raw!("books.author ILIKE {pattern}"))
            .select_column(Book::id);
        let copies = BookCopy::query()
            .filter(db::raw!("book_copies.inventory_no ILIKE {pattern}") | BookCopy::book_id.is_in(books))
            .select_column(BookCopy::id);
        let members = Member::query()
            .filter(
                db::raw!("members.name ILIKE {pattern}")
                    | db::raw!("members.member_no ILIKE {pattern}")
                    | db::raw!("members.phone ILIKE {pattern}"),
            )
            .select_column(Member::id);

        Loan::book_copy_id.is_in(copies) | Loan::member_id.is_in(members)
    }
}

#[factory(Loan)]
pub struct LoanFactory;

impl LoanFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Loan> {
        create!(Loan {
            copy: BookCopy::factory(),
            member: Member::factory(),
            borrowed_at: laravel::now(),
            due_at: laravel::time::today().plus(14.days()),
        })
    }
}
