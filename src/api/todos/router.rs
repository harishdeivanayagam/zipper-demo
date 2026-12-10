//! /api/todos — collection routes.

use crate::repo::todo::{self, Todo};
use axum::{http::StatusCode, Json};
use serde::Deserialize;
use zipper::core::api;

#[derive(Deserialize)]
pub struct CreateTodo {
    pub title: String,
}

fn internal_error(err: anyhow::Error) -> (StatusCode, String) {
    eprintln!("error: {err:#}");
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}

#[api]
pub async fn get() -> Result<Json<Vec<Todo>>, (StatusCode, String)> {
    todo::list().await.map(Json).map_err(internal_error)
}

#[api]
pub async fn post(Json(payload): Json<CreateTodo>) -> Result<(StatusCode, Json<Todo>), (StatusCode, String)> {
    if payload.title.trim().is_empty() {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "title cannot be empty".into()));
    }
    todo::create(&payload.title)
        .await
        .map(|t| (StatusCode::CREATED, Json(t)))
        .map_err(internal_error)
}
