//! Server actions for /todos/* pages, addressed as `/__actions/todos/<name>`.

use crate::repo::todo;
use zipper::core::action;

#[action]
pub async fn toggle_todo(id: i64, done: bool) -> Result<bool, String> {
    todo::set_done(id, done).await.map_err(|e| e.to_string())
}

#[action]
pub async fn delete_todo(id: i64) -> Result<bool, String> {
    todo::delete(id).await.map_err(|e| e.to_string())
}
