use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").references("users");
            table.string("name");
            table.long_text("description").nullable();
            table.timestamp("archived_at").nullable();
            table.soft_deletes();
            table.timestamps();
        })
        .await
}
