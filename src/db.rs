use sqlx::sqlite::SqlitePool;

/// Connect to SQLite and apply embedded migrations.
///
/// URLs:
/// - persistent file: `sqlite://synapse-os.db?mode=rwc`
/// - tests:           `sqlite::memory:` (single-connection pool is created by
///   callers for shared in-memory state; file URLs are the default elsewhere)
pub async fn connect_and_migrate(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect(url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}
