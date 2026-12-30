use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.string("task_name");
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.text("description").nullable();
            table.string("status").default("Pending");
            table.string("started_at").nullable();
            table.string("finished_at").nullable();
            table.string("deadline").nullable();
            table.timestamps();
        })
        .await
}
