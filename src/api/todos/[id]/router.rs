//! /api/todos/{id} — item routes.

use crate::repo::todo::{self, Todo};
use axum::{extract::Path, http::StatusCode, Json};
use serde::Deserialize;
use zipper::core::api;

#[derive(Deserialize)]
pub struct UpdateTodo {
    pub done: Option<bool>,
}

fn internal_error(err: anyhow::Error) -> (StatusCode, String) {
    eprintln!("error: {err:#}");
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}

#[api]
pub async fn get(Path(id): Path<i64>) -> Result<Json<Todo>, (StatusCode, String)> {
    match todo::get(id).await.map_err(internal_error)? {
        Some(t) => Ok(Json(t)),
        None => Err((StatusCode::NOT_FOUND, format!("todo {id} not found"))),
    }
}

#[api]
pub async fn put(Path(id): Path<i64>, Json(payload): Json<UpdateTodo>) -> Result<Json<Todo>, (StatusCode, String)> {
    if let Some(done) = payload.done {
        todo::set_done(id, done).await.map_err(internal_error)?;
    }
    match todo::get(id).await.map_err(internal_error)? {
        Some(t) => Ok(Json(t)),
        None => Err((StatusCode::NOT_FOUND, format!("todo {id} not found"))),
    }
}

#[api]
pub async fn delete(Path(id): Path<i64>) -> Result<StatusCode, (StatusCode, String)> {
    if todo::delete(id).await.map_err(internal_error)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, format!("todo {id} not found")))
    }
}
