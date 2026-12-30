use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sprint_tasks", |table| {
            table.id();
            table.foreign_id("sprint_id").constrained().cascade_on_delete();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("assigned_to").constrained_to("users").cascade_on_delete();
            table.text("file_path").nullable();
            table.text("comment").nullable();
            table.timestamps();

            table.unique(["sprint_id", "task_id"]);
        })
        .await
}
