use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("loans", |table| {
            table.id();
            table.foreign_id("book_copy_id").constrained().restrict_on_delete();
            table.foreign_id("member_id").constrained().restrict_on_delete();
            table.foreign_id("issued_by").nullable().references("users").null_on_delete();
            table.foreign_id("returned_by").nullable().references("users").null_on_delete();
            table.timestamp("borrowed_at");
            table.date("due_at").index();
            table.timestamp("returned_at").nullable().index();
            table.integer("renewals").default(0);
            table.string("note").nullable();
            table.timestamps();
        })
        .await?;

    // A copy can be out on at most one loan at a time.
    tx.query("CREATE UNIQUE INDEX loans_open_copy_unique ON loans (book_copy_id) WHERE returned_at IS NULL")
        .statement()
        .await?;

    Ok(())
}
