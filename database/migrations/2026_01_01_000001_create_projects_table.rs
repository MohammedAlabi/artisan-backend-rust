use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.string("name");
            table.text("description").nullable();
            table.string("status").default("Pending");
            table.string("deadline").nullable();
            table.foreign_id("owner_id").constrained_to("users").cascade_on_delete();
            table.timestamps();
        })
        .await
}
