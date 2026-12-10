//! /api/upload — multipart file upload target for the Dropzone demo.

use axum::{extract::Multipart, http::StatusCode, Json};
use serde::Serialize;
use zipper::core::api;

#[derive(Serialize)]
pub struct UploadResult {
    pub files: Vec<String>,
}

#[api]
pub async fn post(mut multipart: Multipart) -> Result<Json<UploadResult>, (StatusCode, String)> {
    let mut files = Vec::new();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?
    {
        if field.file_name().is_some() {
            if let Some(name) = field.file_name().map(str::to_string) {
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                eprintln!("upload: {name} ({} bytes)", data.len());
                files.push(name);
            }
        }
    }
    Ok(Json(UploadResult { files }))
}
