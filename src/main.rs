use actix_web::{web, App, HttpServer, middleware::Logger};
use crate::handlers::*;

mod handlers;

extern crate alloc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    
    log::info!("Starting Echo test Server on http://0.0.0.0:8081");
    println!("Starting Echo test Server on http://0.0.0.0:8081");

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .route("/health", web::get().to(health_check))
            .route("/file1", web::get().to(download_file1))

    })
    .bind("0.0.0.0:8081")?
    .run()
    .await
}
