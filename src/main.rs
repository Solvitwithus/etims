use axum::{Router, routing::post};
use std::net::SocketAddr;

mod config;
mod routes;
mod services;
mod models;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/sales", post(routes::sales::create_sale));

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    println!("🚀 Server running on {}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
