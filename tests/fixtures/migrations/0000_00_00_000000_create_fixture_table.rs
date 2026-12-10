use laravel::db::Transaction;

/// Creates the `fixture_items` table that the fixture provider ships.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fixture_items", |table| {
            table.id();
            table.timestamps();
        })
        .await
}
