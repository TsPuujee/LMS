use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("books", |table| {
            table.id();
            table.foreign_id("category_id").constrained().restrict_on_delete();
            table.string("title").index();
            table.string("author").index();
            table.string("isbn").length(20).nullable().unique();
            table.string("publisher").nullable();
            table.integer("published_year").nullable();
            table.string("language").length(50).nullable();
            table.integer("pages").nullable();
            table.text("description").nullable();
            table.timestamps();
        })
        .await
}
