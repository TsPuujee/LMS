use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("members", |table| {
            table.id();
            table.string("member_no").length(50).nullable().unique();
            table.string("name").index();
            table.string("phone").length(30).nullable().index();
            table.string("email").nullable();
            table.string("address").nullable();
            table.string("note").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
