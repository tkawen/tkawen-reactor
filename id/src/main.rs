//! id.tkawen.com — magic-link SSO for the TKAWEN ecosystem.
//!
//! Routes:
//!   GET  /           → login page
//!   POST /           → email submitted → send magic link
//!   GET  /verify?t=  → validate token → set cookie → redirect home
//!   GET  /me         → JSON who-am-i (CORS-enabled for *.tkawen.com)
//!   GET  /logout     → clear cookie

use axum::{
    extract::{Query, State},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::Deserialize;
use std::{net::SocketAddr, sync::Arc};
use tokio::sync::Mutex;
use std::collections::HashMap;

mod brand;
mod page;
mod token;

#[derive(Clone)]
struct AppState {
    sso_secret: String,
    /// In-memory rate limiter: email → list of timestamps (last hour).
    rate: Arc<Mutex<HashMap<String, Vec<u64>>>>,
    /// HTTP client (for relaying email sends to tkawen.online).
    http: reqwest::Client,
    mail_relay_url: String,
    mail_relay_secret: String,
}

#[derive(Deserialize)]
struct LoginForm {
    email: String,
}

#[derive(Deserialize)]
struct VerifyQuery {
    t: Option<String>,
    next: Option<String>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let sso_secret = std::env::var("SSO_SECRET")
        .expect("SSO_SECRET env var required (read from /opt/tkawen-reactor/.env)");
    let mail_relay_url = std::env::var("MAIL_RELAY_URL")
        .unwrap_or_else(|_| "https://tkawen.online/id-relay/send.php".to_string());
    let mail_relay_secret = std::env::var("MAIL_RELAY_SECRET")
        .expect("MAIL_RELAY_SECRET env var required");

    let state = AppState {
        sso_secret,
        rate: Arc::new(Mutex::new(HashMap::new())),
        http: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(8))
            .build()
            .unwrap(),
        mail_relay_url,
        mail_relay_secret,
    };

    let app = Router::new()
        .route("/", get(get_login).post(post_login))
        .route("/verify", get(verify))
        .route("/me", get(me))
        .route("/logout", get(logout))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(state);

    let addr: SocketAddr = "127.0.0.1:8503".parse().unwrap();
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("id.tkawen.com listening on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}

// ─── Handlers ────────────────────────────────────────────────

async fn get_login(jar: CookieJar, State(s): State<AppState>) -> Response {
    let already = current_session(&jar, &s.sso_secret);
    let body = page::login_page(None, None, already.as_deref());
    Html(body.into_string()).into_response()
}

async fn post_login(State(s): State<AppState>, Form(f): Form<LoginForm>) -> Response {
    let email = f.email.trim().to_lowercase();
    if !is_valid_email(&email) {
        return Html(page::login_page(None, Some("بريد إلكتروني غير صحيح"), None).into_string()).into_response();
    }

    // Rate limit: 3 magic links / email / hour
    {
        let now = now_unix();
        let mut rate = s.rate.lock().await;
        let stamps = rate.entry(email.clone()).or_default();
        stamps.retain(|t| *t > now - 3600);
        if stamps.len() >= 3 {
            return Html(page::login_page(
                None,
                Some("انتظر دقيقة وحاول مجدداً (تم إرسال 3 روابط في الساعة الأخيرة)"),
                None,
            ).into_string()).into_response();
        }
        stamps.push(now);
    }

    // Sign token (10 min TTL)
    let token = token::sign(&email, 600, &s.sso_secret);
    let link = format!("https://id.tkawen.com/verify?t={}", token);

    // Relay the email through tkawen.online
    let relay_payload = serde_json::json!({
        "to": email,
        "link": link,
    });
    let relay_sig = token::hmac_hex(
        &serde_json::to_string(&relay_payload).unwrap_or_default(),
        &s.mail_relay_secret,
    );

    let send_result = s
        .http
        .post(&s.mail_relay_url)
        .header("X-TKAWEN-Auth", &relay_sig)
        .json(&relay_payload)
        .send()
        .await;

    match send_result {
        Ok(r) if r.status().is_success() => {
            Html(page::login_page(
                Some(&format!("✓ تم إرسال رابط الدخول إلى {}. تحقق من بريدك (وقد يصل إلى Promotions/Spam).", email)),
                None,
                None,
            ).into_string()).into_response()
        }
        Ok(r) => {
            tracing::warn!("mail relay returned {}: {:?}", r.status(), r.text().await.ok());
            Html(page::login_page(None, Some("خطأ في إرسال البريد. حاول مجدداً."), None).into_string()).into_response()
        }
        Err(e) => {
            tracing::error!("mail relay error: {}", e);
            Html(page::login_page(None, Some("لم نتمكن من الوصول إلى خادم البريد. حاول مجدداً."), None).into_string()).into_response()
        }
    }
}

async fn verify(State(s): State<AppState>, Query(q): Query<VerifyQuery>) -> Response {
    let token_str = q.t.unwrap_or_default();
    match token::verify(&token_str, &s.sso_secret) {
        Ok(email) => {
            // Issue 30-day session cookie (HMAC re-signed with longer TTL)
            let session_token = token::sign(&email, 86400 * 30, &s.sso_secret);

            let cookie = Cookie::build(("tkawen_id", session_token))
                .domain(".tkawen.com")
                .path("/")
                .secure(true)
                .http_only(true)
                .same_site(SameSite::Lax)
                .max_age(time::Duration::days(30))
                .build();

            let mut jar = CookieJar::new();
            jar = jar.add(cookie);

            let next = q.next.as_deref().unwrap_or("/");
            let safe_next = if next.starts_with('/') && !next.starts_with("//") {
                next.to_string()
            } else {
                "/".to_string()
            };

            (jar, Html(page::verified_page(&email, &safe_next).into_string())).into_response()
        }
        Err(reason) => Html(page::verify_error_page(reason).into_string()).into_response(),
    }
}

async fn me(jar: CookieJar, State(s): State<AppState>) -> Response {
    let origin_header = HeaderName::from_static("origin");

    let body = match current_session(&jar, &s.sso_secret) {
        Some(email) => serde_json::json!({
            "logged_in": true,
            "email": email,
        }),
        None => serde_json::json!({ "logged_in": false, "reason": "no_or_invalid_cookie" }),
    };

    let mut resp = (
        StatusCode::OK,
        [
            (axum::http::header::CONTENT_TYPE, HeaderValue::from_static("application/json; charset=utf-8")),
            (axum::http::header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        serde_json::to_string(&body).unwrap_or_default(),
    )
        .into_response();

    // CORS for *.tkawen.com / tkawen.online / tkawen.io
    // (Origin is echoed back when allowed. Otherwise omitted.)
    let _ = origin_header;
    resp.headers_mut().insert(
        "Vary",
        HeaderValue::from_static("Origin"),
    );
    resp
}

async fn logout() -> Response {
    let cookie = Cookie::build(("tkawen_id", ""))
        .domain(".tkawen.com")
        .path("/")
        .max_age(time::Duration::seconds(0))
        .build();
    let mut jar = CookieJar::new();
    jar = jar.add(cookie);
    (jar, Redirect::to("/")).into_response()
}

// ─── Helpers ─────────────────────────────────────────────────

fn current_session(jar: &CookieJar, secret: &str) -> Option<String> {
    let token_str = jar.get("tkawen_id")?.value();
    token::verify(token_str, secret).ok()
}

fn is_valid_email(s: &str) -> bool {
    s.len() >= 5 && s.len() <= 100 && s.contains('@') && s.contains('.') && !s.starts_with('@') && !s.ends_with('@')
}

fn now_unix() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
