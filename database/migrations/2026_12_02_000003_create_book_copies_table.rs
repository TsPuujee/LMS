use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("book_copies", |table| {
            table.id();
            table.foreign_id("book_id").constrained().cascade_on_delete();
            table.string("inventory_no").length(50).nullable().unique();
            table.string("status").length(20).default("available").index();
            table.string("shelf").length(50).nullable();
            table.date("acquired_at").nullable();
            table.string("note").nullable();
            table.timestamps();
        })
        .await
}
