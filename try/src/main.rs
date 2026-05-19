//! try.tkawen.com — universal signup portal in Rust.
//! Axum 0.7 + Maud. Matches the tkawen.com dark/spectrum design language.
//! AGPL-3.0-or-later.

use axum::{
    extract::Query,
    http::{header, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use maud::{html, Markup, PreEscaped, DOCTYPE};
use serde::Deserialize;
use std::net::SocketAddr;
use tower_http::compression::CompressionLayer;

mod template;

#[derive(Deserialize, Default)]
struct PageQuery {
    #[serde(default)]
    p: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    ref_: Option<String>,
    #[serde(default)]
    utm_source: Option<String>,
    #[serde(default)]
    utm_medium: Option<String>,
    #[serde(default)]
    utm_campaign: Option<String>,
    #[serde(default)]
    utm_content: Option<String>,
}

#[derive(Deserialize)]
struct SignupForm {
    email: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    phone: String,
    #[serde(default)]
    wilaya: String,
    #[serde(default)]
    product: String,
    #[serde(default)]
    trap: String,  // honeypot
    #[serde(default)]
    utm_source: String,
    #[serde(default)]
    utm_medium: String,
    #[serde(default)]
    utm_campaign: String,
    #[serde(default)]
    utm_content: String,
    #[serde(default, rename = "ref")]
    ref_: String,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();

    let app = Router::new()
        .route("/", get(home))
        .route("/", post(submit))
        .route("/healthz", get(|| async { "ok" }))
        .layer(CompressionLayer::new());

    let addr: SocketAddr = "127.0.0.1:8501".parse().unwrap();
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("try.tkawen.com listening on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn home(Query(q): Query<PageQuery>) -> impl IntoResponse {
    let started = std::time::Instant::now();
    let html = template::page(&q);
    let elapsed = started.elapsed().as_micros();
    let mut resp = (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "private, max-age=0, must-revalidate"),
        ],
        html.into_string(),
    )
        .into_response();
    resp.headers_mut().insert(
        "X-Render-Us",
        HeaderValue::from_str(&elapsed.to_string()).unwrap_or(HeaderValue::from_static("0")),
    );
    resp.headers_mut().insert(
        "Server",
        HeaderValue::from_static(concat!("tkawen-try/", env!("CARGO_PKG_VERSION"), " (axum)")),
    );
    resp
}

async fn submit(Form(f): Form<SignupForm>) -> Response {
    // Honeypot: silently 302 to homepage
    if !f.trap.is_empty() {
        return Redirect::to("/").into_response();
    }

    // Validate email
    let email = f.email.trim().to_lowercase();
    if !is_valid_email(&email) {
        return (StatusCode::BAD_REQUEST, "Invalid email").into_response();
    }

    // Fire to /intel/capture.php on tkawen.online (still where the data lives)
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap();
    let _ = client
        .post("https://tkawen.online/intel/capture.php")
        .json(&serde_json::json!({
            "email": email,
            "name": f.name,
            "phone": f.phone,
            "wilaya": f.wilaya,
            "product": f.product,
            "source": "try-portal-rust",
            "kind": "try_signup",
            "page": "/",
            "utm_source": f.utm_source,
            "utm_medium": f.utm_medium,
            "utm_campaign": f.utm_campaign,
            "utm_content": f.utm_content,
            "ref": f.ref_,
            "_internal": true,
        }))
        .send()
        .await;

    // Build redirect URL to product
    let product = match f.product.as_str() {
        "liqaa" => "https://liqaa.io/register",
        "certify" => "https://algeriacertify.com/register",
        "all" => "https://tkawen.com/",
        _ => "https://mystoq.com/dashboard/register",
    };

    let mut params: Vec<(&str, &str)> = vec![
        ("email", &email),
        ("name", &f.name),
        ("utm_source", "tkawen-try"),
        ("utm_medium", "signup-portal"),
        ("utm_campaign", "try-portal-2026"),
    ];
    let promo = if f.product == "mystoq" || f.product.is_empty() { "TKAWEN90" } else { "" };
    if !promo.is_empty() {
        params.push(("promo", promo));
        params.push(("promo_code", promo));
    }
    let qs = serde_urlencoded::to_string(&params).unwrap_or_default();
    Redirect::to(&format!("{}?{}", product, qs)).into_response()
}

fn is_valid_email(s: &str) -> bool {
    s.len() >= 5
        && s.len() <= 100
        && s.contains('@')
        && s.contains('.')
        && !s.starts_with('@')
        && !s.ends_with('@')
}
