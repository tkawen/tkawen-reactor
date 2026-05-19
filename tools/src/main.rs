//! tools.tkawen.com — TKAWEN free Algerian tools (Yalidine, IBAN, Wilaya, TVA).
//! Single Rust binary, Axum router, Maud templates, official brand v3.

use axum::{routing::get, Router};
use std::net::SocketAddr;
use tower_http::compression::CompressionLayer;

mod brand;
mod index;
mod iban;
mod tva;
mod wilaya;
mod yalidine;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();

    let app = Router::new()
        .route("/", get(index::handler))
        .route("/yalidine.php", get(yalidine::handler))
        .route("/iban.php", get(iban::handler))
        .route("/wilaya.php", get(wilaya::handler))
        .route("/tva.php", get(tva::handler))
        .route("/healthz", get(|| async { "ok" }))
        .layer(CompressionLayer::new());

    let addr: SocketAddr = "127.0.0.1:8502".parse().unwrap();
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("tools.tkawen.com listening on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}
