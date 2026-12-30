use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("project_users", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("role").default("Member");
            table.string("status").default("Active");
            table.timestamps();

            table.unique(["user_id", "project_id"]);
        })
        .await
}
