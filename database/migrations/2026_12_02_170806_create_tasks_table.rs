use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("project_id").references("projects");
            table.string("title");
            table.enumeration("priority", ["low", "normal", "high"]);
            table.enumeration("status", ["todo", "in_progress", "done"]);
            table.timestamp("due_at").nullable();
            table.timestamp("completed_at").nullable();

            table.timestamps();
            table.soft_deletes();
        })
        .await
}
