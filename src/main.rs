//! Configurateur (composition root) : le seul fichier qui connaît à la fois le domaine ET les adapters.
use ex02_hexagonal::adapters::http::{App, router};
use ex02_hexagonal::adapters::sqlite::SqliteStore;
use ex02_hexagonal::adapters::system::{ConsoleNotifier, ConsolePayment, SystemClock};

#[tokio::main]
async fn main() {
    let store = SqliteStore::open("billetterie.sqlite").expect("ouverture de la base");
    store.seed_demo_concert().expect("seed");

    let app = App {
        store: Box::new(store),
        clock: Box::new(SystemClock),
        payment: Box::new(ConsolePayment),
        notifier: Box::new(ConsoleNotifier),
    };

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.unwrap();
    println!("Billetterie (hexagonale) sur http://localhost:{port}");
    axum::serve(listener, router(app)).await.unwrap();
}
