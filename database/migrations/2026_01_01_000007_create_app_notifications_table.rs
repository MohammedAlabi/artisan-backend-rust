use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind");
            table.string("title");
            table.text("message");
            table.text("data").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();
        })
        .await
}
