use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sprints", |table| {
            table.id();
            table.string("name");
            table.text("description").nullable();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("status").default("active");
            table.string("must_start_at").nullable();
            table.string("finished_at").nullable();
            table.string("deadline").nullable();
            table.timestamps();
        })
        .await
}
