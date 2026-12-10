//! Database initiation and access only. Queries live in the `repo` folder.

use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use std::path::Path;
use std::sync::OnceLock;

static POOL: OnceLock<SqlitePool> = OnceLock::new();

pub async fn init() -> anyhow::Result<()> {
    // resolve relative to the crate so the app runs from any cwd
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        format!("sqlite://{}?mode=rwc", base.join("todos.db").display())
    });
    
    // apply pending lumnia migrations (example-app/schema.lumnia + migrations/)
    lumnia::migrate_up_in(base, Some(&db_url)).await?;

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;
    let _ = POOL.set(pool);
    Ok(())
}

pub fn pool() -> &'static SqlitePool {
    POOL.get().expect("db pool not initialized")
}
