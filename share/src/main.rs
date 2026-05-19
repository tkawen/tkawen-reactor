//! share.tkawen.com — referral landing.
//!
//! GET /?r=CODE
//!   - Validates code format (4-16 alphanumeric uppercase)
//!   - Sets cookie tkawen_ref=CODE (.tkawen.com, 30 days, NOT HttpOnly so JS can read for analytics)
//!   - Shows beautiful "friend invited you" page with brand v3
//!   - CTA → https://try.tkawen.com/?p=mystoq&ref=CODE&utm_source=referral

use axum::{
    extract::Query,
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use maud::{html, PreEscaped, DOCTYPE};
use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Deserialize, Default)]
struct ShareQuery {
    #[serde(default)] r: Option<String>,
    #[serde(default)] code: Option<String>,
}

const TKAWEN_MARK: &str = r##"<svg viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" fill="none" role="img" aria-label="TKAWEN" class="tkw-mark">
  <defs>
    <linearGradient id="pm-back" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="50%" stop-color="#1d4ed8"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient>
    <linearGradient id="pm-mid" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="50%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#1e40af"/></linearGradient>
    <linearGradient id="pm-front" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="50%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient>
    <radialGradient id="pm-shine" cx="24" cy="6" r="11" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#ffffff" stop-opacity="0.34"/><stop offset="100%" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
    <filter id="pm-cast" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur in="SourceAlpha" stdDeviation="0.75"/><feOffset dx="0.4" dy="1.2"/><feComponentTransfer><feFuncA type="linear" slope="0.5"/></feComponentTransfer><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter>
  </defs>
  <rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#pm-back)"/>
  <rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#pm-mid)"/>
  <rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#pm-front)" filter="url(#pm-cast)"/>
  <rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#pm-shine)"/>
</svg>"##;

const CSS: &str = r##"
*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%}
body{margin:0;min-height:100vh;color:#f8fafc;
  font-family:'Inter','Cairo',-apple-system,sans-serif;
  letter-spacing:-.01em;line-height:1.5;direction:rtl;text-align:right;
  background:
    radial-gradient(ellipse 80% 60% at 50% -10%,rgba(59,130,246,.18),transparent 55%),
    radial-gradient(ellipse 60% 40% at 50% 110%,rgba(96,165,250,.10),transparent 55%),
    #020617;
  -webkit-font-smoothing:antialiased;display:grid;place-items:center;padding:24px}
.lat{font-family:'Inter',sans-serif;direction:ltr;unicode-bidi:embed}

.card{width:100%;max-width:480px;text-align:center;
  background:linear-gradient(180deg,rgba(15,23,42,.78) 0%,rgba(15,23,42,.55) 100%);
  border:1px solid rgba(148,163,184,.14);border-radius:20px;padding:42px 32px;
  backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px)}

.brand-block{display:flex;flex-direction:column;align-items:center;gap:14px;margin-bottom:24px;direction:ltr}
.tkw-mark{width:52px;height:52px;display:block;animation:liftIn .6s cubic-bezier(.2,.7,.3,1.2)}
@keyframes liftIn{from{transform:scale(.8) translateY(8px);opacity:0}to{transform:none;opacity:1}}

.brand-wordmark{font-family:'Inter',sans-serif;font-weight:900;font-size:22px;letter-spacing:-.05em;color:#fff}
.tag{display:inline-block;font-size:11px;font-weight:700;letter-spacing:.12em;
  color:#93c5fd;background:rgba(96,165,250,.10);padding:5px 12px;border-radius:999px;
  margin-bottom:14px;text-transform:uppercase;font-family:'Inter',sans-serif;direction:ltr}

h1{font-family:'Inter','Cairo',sans-serif;margin:0 0 12px;font-size:25px;font-weight:900;
  letter-spacing:-.02em;line-height:1.35;
  background:linear-gradient(180deg,#fff 0%,#cbd5e1 95%);
  -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
.lede{color:#94a3b8;font-size:14px;line-height:1.7;margin:0 0 24px}

.reward{background:linear-gradient(135deg,rgba(59,130,246,.12),rgba(15,23,42,.55));
  border:1px solid rgba(96,165,250,.32);border-radius:14px;padding:20px 22px;
  margin-bottom:22px;text-align:right;direction:rtl}
.reward-h{font-size:11px;color:#93c5fd;font-weight:800;letter-spacing:.08em;
  margin-bottom:12px;text-transform:uppercase;font-family:'Inter',sans-serif;direction:ltr;text-align:right}
.reward-row{display:flex;align-items:center;gap:10px;padding:6px 0;font-size:14px;color:#f8fafc;line-height:1.7}
.reward-num{flex-shrink:0;display:inline-grid;place-items:center;width:24px;height:24px;
  border-radius:50%;background:rgba(96,165,250,.18);color:#93c5fd;
  font-family:'JetBrains Mono',monospace;font-weight:800;font-size:12px}

.cta{display:inline-block;padding:15px 32px;border-radius:11px;
  background:linear-gradient(135deg,#3b82f6 0%,#1d4ed8 100%);
  color:#fff;text-decoration:none;font-weight:800;font-size:15px;letter-spacing:-.01em;
  transition:transform .15s,box-shadow .18s;
  box-shadow:0 8px 22px -8px rgba(29,78,216,.5)}
.cta:hover{transform:translateY(-1px);box-shadow:0 16px 32px -10px rgba(29,78,216,.7)}
.meta{margin-top:12px;font-size:11px;color:#475569}

.ref-code{display:inline-block;margin-top:18px;padding:5px 12px;
  background:rgba(255,255,255,.06);border-radius:6px;
  font-family:'JetBrains Mono',monospace;font-size:11px;color:#94a3b8;direction:ltr}

.invalid-icon{width:64px;height:64px;border-radius:50%;background:rgba(245,158,11,.15);
  color:#f59e0b;display:grid;place-items:center;margin:0 auto 14px;font-size:32px;
  border:2px solid rgba(245,158,11,.25)}
"##;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let app = Router::new()
        .route("/", get(landing))
        .route("/healthz", get(|| async { "ok" }));

    let addr: SocketAddr = "127.0.0.1:8504".parse().unwrap();
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("share.tkawen.com listening on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}

fn sanitize_code(raw: &str) -> Option<String> {
    let cleaned: String = raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(16)
        .collect::<String>()
        .to_uppercase();
    if cleaned.len() >= 4 && cleaned.len() <= 16 { Some(cleaned) } else { None }
}

async fn landing(Query(q): Query<ShareQuery>) -> Response {
    let raw = q.r.or(q.code).unwrap_or_default();
    let code = sanitize_code(&raw);

    let body = match &code {
        Some(c) => valid_invite_body(c),
        None => invalid_body(),
    };

    // If valid code, set the cookie. (NOT HttpOnly so JS can read for analytics.)
    let mut jar = CookieJar::new();
    if let Some(c) = &code {
        let cookie = Cookie::build(("tkawen_ref", c.clone()))
            .domain(".tkawen.com")
            .path("/")
            .secure(true)
            .same_site(SameSite::Lax)
            .max_age(time::Duration::days(30))
            .build();
        jar = jar.add(cookie);
    }

    (jar, Html(body)).into_response()
}

fn page_head(title: &str) -> maud::Markup {
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
            meta name="color-scheme" content="dark";
            meta name="theme-color" content="#020617";
            meta name="robots" content="noindex,nofollow";
            title { (title) }
            link rel="icon" type="image/svg+xml" href="https://brand.tkawen.com/parent/tkawen-mark.svg";
            link rel="preconnect" href="https://fonts.googleapis.com";
            link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
            link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800;900&family=Cairo:wght@400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;700&display=swap";
            style { (PreEscaped(CSS)) }
        }
    }
}

fn valid_invite_body(code: &str) -> String {
    html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            (page_head("دعوة من صديق · TKAWEN"))
            body {
                div.card {
                    div.brand-block {
                        (PreEscaped(TKAWEN_MARK))
                        span.brand-wordmark { "tkawen" }
                    }
                    span.tag { "دعوة خاصّة" }
                    h1 { "صديقك دعاك إلى TKAWEN" }
                    p.lede { "احصل على عرض حصريّ — 90 يوماً من MyStoq + إعداد كامل، مجاناً." }
                    div.reward {
                        div.reward-h { "ما تحصل عليه أنت" }
                        div.reward-row { span.reward-num { "1" } span { "متجر إلكتروني كامل مجاناً 90 يوماً" } }
                        div.reward-row { span.reward-num { "2" } span { "جلسة إعداد شخصية معنا" } }
                        div.reward-row { span.reward-num { "3" } span { "10 منتجات + قالب جاهز" } }
                    }
                    a class="cta" href={ "https://try.tkawen.com/?p=mystoq&ref=" (code) "&utm_source=referral&utm_medium=share&utm_campaign=referral-program" } {
                        "ابدأ الآن  ←"
                    }
                    div.meta { "بدون بطاقة بنكية · 3 دقائق" }
                    div.ref-code { "REF: " (code) }
                }
            }
        }
    }.into_string()
}

fn invalid_body() -> String {
    html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            (page_head("TKAWEN · دعوة"))
            body {
                div.card {
                    div.brand-block {
                        (PreEscaped(TKAWEN_MARK))
                        span.brand-wordmark { "tkawen" }
                    }
                    div.invalid-icon { "?" }
                    h1 { "رمز الدعوة غير صحيح" }
                    p.lede { "الرابط لا يحتوي على رمز إحالة صالح. لا مشكلة — تستطيع الانضمام مباشرة." }
                    a class="cta" href="https://try.tkawen.com/" { "جرّب MyStoq مجاناً  ←" }
                }
            }
        }
    }.into_string()
}
