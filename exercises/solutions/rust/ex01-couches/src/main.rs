use std::sync::{Arc, Mutex};

use ex01_couches::controllers::reservation_controller::{AppState, router};
use ex01_couches::db;

#[tokio::main]
async fn main() {
    let conn = db::open();
    db::seed(&conn);
    let state = AppState { db: Arc::new(Mutex::new(conn)) };

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.unwrap();
    println!("Billetterie (couches) sur http://localhost:{port}");
    axum::serve(listener, router(state)).await.unwrap();
}
