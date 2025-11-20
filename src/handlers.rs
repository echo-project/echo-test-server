use actix_files::NamedFile;
use actix_web::{error::ErrorInternalServerError, HttpRequest, HttpResponse, Result};
use serde_json::json;
use std::path::Path;

pub async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "status": "healthy",
        "service": "echo-test-server"
    })))
}


pub async fn download_file1(req: HttpRequest) -> Result<HttpResponse> {
    let file_path = Path::new("assets").join("file1");
    let file = NamedFile::open_async(file_path)
        .await
        .map_err(ErrorInternalServerError)?;

    Ok(file.into_response(&req))
}
