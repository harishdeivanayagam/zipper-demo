//! Server actions (Next-JS style). Callable from the client — the macro
//! generates a JSON dispatcher; the vanilla-JS runtime POSTs to
//! `/__actions/<name>` and the page reloads on success (lifecycle).

use crate::repo::todo::{self, Todo};
use zipper::core::action;

#[action]
pub async fn add_todo(title: String) -> Result<Todo, String> {
    if title.trim().is_empty() {
        return Err("title cannot be empty".to_string());
    }
    todo::create(title.trim()).await.map_err(|e| e.to_string())
}

#[action]
pub async fn clear_todos() -> Result<u64, String> {
    todo::clear().await.map_err(|e| e.to_string())
}
