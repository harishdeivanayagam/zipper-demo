//! Todo queries and model.

use crate::db;
use sqlx::Row;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

fn from_row(row: &sqlx::sqlite::SqliteRow) -> Todo {
    Todo {
        id: row.get::<i64, _>("id"),
        title: row.get::<String, _>("title"),
        done: row.get::<i64, _>("done") != 0,
    }
}

pub async fn list() -> anyhow::Result<Vec<Todo>> {
    let rows = sqlx::query("SELECT id, title, done FROM todos ORDER BY id")
        .fetch_all(db::pool())
        .await?;
    Ok(rows.iter().map(from_row).collect())
}

pub async fn get(id: i64) -> anyhow::Result<Option<Todo>> {
    let row = sqlx::query("SELECT id, title, done FROM todos WHERE id = ?1")
        .bind(id)
        .fetch_optional(db::pool())
        .await?;
    Ok(row.as_ref().map(from_row))
}

pub async fn create(title: &str) -> anyhow::Result<Todo> {
    let row = sqlx::query("INSERT INTO todos (title, done) VALUES (?1, 0) RETURNING id, title, done")
        .bind(title)
        .fetch_one(db::pool())
        .await?;
    Ok(from_row(&row))
}

pub async fn set_done(id: i64, done: bool) -> anyhow::Result<bool> {
    let r = sqlx::query("UPDATE todos SET done = ?1 WHERE id = ?2")
        .bind(done as i64)
        .bind(id)
        .execute(db::pool())
        .await?;
    Ok(r.rows_affected() > 0)
}

pub async fn delete(id: i64) -> anyhow::Result<bool> {
    let r = sqlx::query("DELETE FROM todos WHERE id = ?1")
        .bind(id)
        .execute(db::pool())
        .await?;
    Ok(r.rows_affected() > 0)
}

pub async fn clear() -> anyhow::Result<u64> {
    let r = sqlx::query("DELETE FROM todos").execute(db::pool()).await?;
    Ok(r.rows_affected())
}
