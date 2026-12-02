use laravel::db;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::resources::BookSummary;
use crate::models::{Book, BookCopy, CopyStatus, Member};
use crate::support::like_pattern;

#[laravel::query]
pub struct Lookup {
    #[default]
    pub q: String,
}

#[derive(Serialize)]
pub struct MemberLookup {
    id: i64,
    member_no: Option<String>,
    name: String,
    phone: Option<String>,
    is_active: bool,
    open_loans_count: u64,
}

#[derive(Serialize)]
pub struct CopyLookup {
    id: i64,
    book_id: i64,
    inventory_no: Option<String>,
    status: CopyStatus,
    shelf: Option<String>,
    book: Option<BookSummary>,
}

pub async fn members(Query(lookup): Query<Lookup>) -> laravel::Result<Json<Vec<MemberLookup>>> {
    let term = lookup.q.trim().to_owned();

    let members = Member::query()
        .with_count(Member::open_loans)
        .filter((!term.is_empty()).then(|| Member::matching(&term)))
        .order_by(Member::is_active.desc())
        .order_by(Member::name)
        .limit(10)
        .get()
        .await?;

    Ok(Json(
        members
            .into_iter()
            .map(|member| MemberLookup {
                open_loans_count: member.open_loans.count(),
                id: member.id,
                member_no: member.member_no,
                name: member.name,
                phone: member.phone,
                is_active: member.is_active,
            })
            .collect(),
    ))
}

pub async fn copies(Query(lookup): Query<Lookup>) -> laravel::Result<Json<Vec<CopyLookup>>> {
    let term = lookup.q.trim().to_owned();

    let matching = (!term.is_empty()).then(|| {
        let pattern = like_pattern(&term);
        let books = Book::query()
            .filter(
                db::raw!("books.title ILIKE {pattern}")
                    | db::raw!("books.author ILIKE {pattern}")
                    | db::raw!("books.isbn ILIKE {pattern}"),
            )
            .select_column(Book::id);

        db::raw!("book_copies.inventory_no ILIKE {pattern}") | BookCopy::book_id.is_in(books)
    });

    let copies = BookCopy::query()
        .with(BookCopy::book)
        .filter(matching)
        // Available copies first, then the rest so the librarian can see why.
        .order_by(db::raw!("CASE WHEN status = 'available' THEN 0 ELSE 1 END"))
        .order_by(BookCopy::inventory_no)
        .limit(15)
        .get()
        .await?;

    Ok(Json(
        copies
            .iter()
            .map(|copy| CopyLookup {
                id: copy.id,
                book_id: copy.book_id,
                inventory_no: copy.inventory_no.clone(),
                status: copy.status,
                shelf: copy.shelf.clone(),
                book: copy.book.try_loaded().map(BookSummary::from),
            })
            .collect(),
    ))
}
