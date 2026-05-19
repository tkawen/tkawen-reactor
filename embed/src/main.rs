//! embed.tkawen.com — drop-in capture widget for partner sites.

use axum::{
    extract::Query,
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use maud::{html, PreEscaped, DOCTYPE};
use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Deserialize, Default)]
struct CaptureParams {
    #[serde(default)] theme: Option<String>,
    #[serde(default)] source: Option<String>,
    #[serde(default)] headline: Option<String>,
    #[serde(default)] desc: Option<String>,
    #[serde(default)] cta: Option<String>,
    #[serde(default)] promo: Option<String>,
    #[serde(default)] target: Option<String>,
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

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let app = Router::new()
        .route("/", get(directory))
        .route("/capture.html", get(capture_widget))
        .route("/healthz", get(|| async { "ok" }));

    let addr: SocketAddr = "127.0.0.1:8505".parse().unwrap();
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("embed.tkawen.com listening on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn capture_widget(Query(p): Query<CaptureParams>) -> Response {
    let theme = p.theme.as_deref().unwrap_or("light");
    let theme = if theme == "dark" { "dark" } else { "light" };
    let source = p.source.as_deref().unwrap_or("partner");
    let headline = p.headline.as_deref().unwrap_or("احصل على عرض حصري 90 يوم مجاناً");
    let desc = p.desc.as_deref().unwrap_or("منصة MyStoq — متجر إلكتروني جزائري كامل. اترك بريدك ونرسل لك الرابط فوراً.");
    let cta = p.cta.as_deref().unwrap_or("اشترك");
    let target = p.target.as_deref().unwrap_or("mystoq");

    let body = html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "TKAWEN · اشترك" }
                meta name="robots" content="noindex,nofollow";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800;900&family=Cairo:wght@400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;700&display=swap";
                style { (PreEscaped(widget_css())) }
            }
            body class=(theme) {
                div.box {
                    div.brand-row {
                        (PreEscaped(TKAWEN_MARK))
                        span.brand-wm { "tkawen" }
                    }
                    h2 { (headline) }
                    p.desc { (desc) }
                    form id="f" autocomplete="on" {
                        div.row {
                            input type="email" name="email" placeholder="you@example.com" required autocomplete="email";
                            input type="text" name="trap" class="trap" tabindex="-1" autocomplete="off" aria-hidden="true";
                            button type="submit" id="btn" { (cta) }
                        }
                    }
                    div.ok id="ok" { "✓ تم! تحقق من بريدك خلال دقيقتين." }
                    div.err id="err" {}
                    div.meta { "Powered by " a href="https://tkawen.com" target="_blank" { "TKAWEN" } }
                }
                script {
                    (PreEscaped(format!(r##"
                    const f=document.getElementById('f'),ok=document.getElementById('ok'),err=document.getElementById('err'),btn=document.getElementById('btn');
                    const SOURCE={source:?},TARGET={target:?},PROMO={promo:?};
                    const ORIG_CTA={cta:?};
                    f.addEventListener('submit',async e=>{{
                      e.preventDefault();err.classList.remove('show');btn.disabled=true;btn.textContent='...';
                      const fd=new FormData(f);
                      try{{
                        const r=await fetch('https://tkawen.online/intel/capture.php',{{
                          method:'POST',headers:{{'Content-Type':'application/json'}},credentials:'include',
                          body:JSON.stringify({{
                            email:fd.get('email'),
                            source:'embed-'+SOURCE,
                            page:'/embed/capture.html',
                            kind:'embed_signup',
                            fields:{{target:TARGET,promo:PROMO,host:document.referrer}},
                            utm_source:SOURCE,utm_medium:'embed-widget',
                            trap:fd.get('trap'),
                          }}),
                        }});
                        const d=await r.json();
                        if(d.ok){{f.style.display='none';ok.classList.add('show');try{{parent.postMessage({{kind:'tkawen_embed_signup',email:fd.get('email')}},'*');}}catch(e){{}}}}
                        else{{err.textContent=d.error==='rate_limited'?'انتظر دقيقة وحاول مجدداً':'خطأ — حاول مجدداً';err.classList.add('show');btn.disabled=false;btn.textContent=ORIG_CTA;}}
                      }}catch(e){{err.textContent='خطأ في الاتصال';err.classList.add('show');btn.disabled=false;btn.textContent=ORIG_CTA;}}
                    }});
                    fetch('https://tkawen.online/intel/capture.php?event=1',{{
                      method:'POST',headers:{{'Content-Type':'application/json'}},credentials:'include',
                      body:JSON.stringify({{kind:'embed_view',source:'embed-'+SOURCE,page:'/embed/capture.html',referrer:document.referrer}}),
                    }}).catch(()=>{{}});
                    "##, source=source, target=target, promo=p.promo.as_deref().unwrap_or(""), cta=cta)))
                }
            }
        }
    };

    Html(body.into_string()).into_response()
}

fn widget_css() -> &'static str {
    r##"
    *,*::before,*::after{box-sizing:border-box;margin:0;padding:0}
    html,body{font-family:'Inter','Cairo',-apple-system,sans-serif;direction:rtl;text-align:right;-webkit-font-smoothing:antialiased}
    body{padding:20px;background:transparent}
    body.light{color:#0f172a}
    body.light .box{background:#fff;border-color:#e2e8f0;box-shadow:0 1px 3px rgba(0,0,0,.05)}
    body.light input{background:#f8fafc;border-color:#e2e8f0;color:#0f172a}
    body.light .desc{color:#64748b}
    body.light h2{color:#0f172a}
    body.dark{color:#f8fafc}
    body.dark .box{background:#0f172a;border-color:rgba(148,163,184,.14)}
    body.dark input{background:#020617;border-color:rgba(148,163,184,.18);color:#f8fafc}
    body.dark .desc{color:#94a3b8}

    .box{padding:22px 24px;border:1px solid;border-radius:14px;max-width:560px;margin:0 auto;backdrop-filter:blur(8px)}
    .brand-row{display:flex;align-items:center;gap:8px;margin-bottom:12px;direction:ltr}
    .tkw-mark{width:22px;height:22px}
    .brand-wm{font-family:'Inter',sans-serif;font-weight:900;font-size:13px;letter-spacing:-.04em;color:#3b82f6}
    h2{font-family:'Inter','Cairo',sans-serif;font-size:17px;font-weight:800;letter-spacing:-.02em;line-height:1.4;margin-bottom:6px}
    .desc{font-size:13px;line-height:1.65;margin-bottom:14px}

    .row{display:flex;gap:8px}
    input[type=email]{flex:1;padding:11px 14px;font-size:14px;border:1px solid;border-radius:9px;
      outline:none;font-family:'JetBrains Mono',monospace;direction:ltr;text-align:left;transition:border-color .15s,box-shadow .15s}
    input:focus{border-color:#3b82f6;box-shadow:0 0 0 3px rgba(59,130,246,.18)}
    button{padding:11px 22px;background:linear-gradient(135deg,#3b82f6,#1d4ed8);color:#fff;
      border:0;border-radius:9px;font-weight:800;cursor:pointer;font-family:inherit;font-size:13.5px;white-space:nowrap;
      letter-spacing:-.01em;transition:transform .15s;box-shadow:0 6px 16px -6px rgba(29,78,216,.4)}
    button:hover{transform:translateY(-1px)}
    button:disabled{opacity:.6;cursor:not-allowed;transform:none}
    .trap{position:absolute;left:-9999px}

    .ok{padding:14px;text-align:center;background:rgba(16,185,129,.10);
      border:1px solid rgba(16,185,129,.3);border-radius:9px;color:#10b981;
      font-weight:700;font-size:13px;margin-top:12px;display:none}
    .ok.show{display:block}
    .err{padding:11px;background:rgba(239,68,68,.10);color:#ef4444;border-radius:7px;
      font-size:12.5px;margin-top:12px;display:none;text-align:right}
    .err.show{display:block}

    .meta{margin-top:10px;font-size:11px;color:#94a3b8;text-align:left;direction:ltr}
    .meta a{color:#3b82f6;text-decoration:none;font-weight:700}
    "##
}

async fn directory() -> Response {
    let body = html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "أدوات الإضافة الخارجية · TKAWEN" }
                meta name="description" content="أضف أدوات TKAWEN إلى موقعك بسطر iframe واحد.";
                link rel="canonical" href="https://embed.tkawen.com/";
                link rel="icon" type="image/svg+xml" href="https://brand.tkawen.com/parent/tkawen-mark.svg";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800;900&family=Cairo:wght@400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;700&display=swap";
                style { (PreEscaped(directory_css())) }
            }
            body {
                header.topbar {
                    a.brand-row href="https://tkawen.com" {
                        (PreEscaped(TKAWEN_MARK))
                        span.brand-wm { "tkawen" }
                        span.brand-sub { "· embed" }
                    }
                    a.top-link href="https://tkawen.com" { "← tkawen.com" }
                }
                section.hero {
                    span.eyebrow {
                        span.dot {}
                        span { "أدوات Drop-in" }
                    }
                    h1 { "أدوات " span.accent { "TKAWEN" } " على موقعك" }
                    p.lede { "انسخ سطر iframe، الصقه في صفحتك، انتهى. يعمل على WordPress، Shopify، أي HTML." }
                }
                main {
                    section.col {
                        h2 { "1. لقطة البريد (Lead Capture)" }
                        p.col-p { "شارة بسيطة تجمع البريد، تربطه تلقائياً بحملاتك في dashboard." }
                        div.demo-box {
                            iframe src="/capture.html?theme=light&source=demo-light" width="100%" height="280" frameborder="0" loading="lazy" style="border:0;display:block;border-radius:8px;" {}
                        }
                        div.snippet-h { "انسخ هذا الكود:" }
                        pre { code {
                            "<iframe\n  src=" span.hl { r#""https://embed.tkawen.com/capture.html?theme=light&source=YOUR-SITE""# } "\n  width=\"100%\" height=\"280\" frameborder=\"0\" loading=\"lazy\"\n  style=\"border:0;display:block;\">\n</iframe>"
                        } }
                        div.snippet-h style="margin-top:18px" { "خيارات URL:" }
                        div.feat {
                            div.feat-item { strong { "theme" } " light · dark" }
                            div.feat-item { strong { "source" } " اسم موقعك (للإحصاء)" }
                            div.feat-item { strong { "headline" } " عنوان مخصّص" }
                            div.feat-item { strong { "desc" } " وصف مخصّص" }
                            div.feat-item { strong { "cta" } " نص الزرّ" }
                            div.feat-item { strong { "target" } " mystoq · liqaa" }
                        }
                    }
                    section.grid-2 {
                        div.col {
                            h2 { "مثال داكن" }
                            iframe src="/capture.html?theme=dark&source=demo-dark&headline=%D8%A7%D9%86%D8%B6%D9%85%20%D9%84%D8%B4%D8%A8%D9%83%D8%A9%20TKAWEN&cta=%D8%A7%D9%86%D8%B6%D9%85" width="100%" height="280" frameborder="0" loading="lazy" style="border:0;display:block" {}
                        }
                        div.col {
                            h2 { "مثال MyStoq" }
                            iframe src="/capture.html?theme=light&source=demo-mystoq&headline=90%20%D9%8A%D9%88%D9%85%20%D9%85%D8%AC%D8%A7%D9%86%D8%A7&desc=%D9%85%D8%AA%D8%AC%D8%B1%20%D8%A5%D9%84%D9%83%D8%AA%D8%B1%D9%88%D9%86%D9%8A&cta=%D8%AC%D8%B1%D8%A8%20%D8%A7%D9%84%D8%A2%D9%86" width="100%" height="300" frameborder="0" loading="lazy" style="border:0;display:block" {}
                        }
                    }
                    section.col {
                        h2 { "كل الـ Leads تصلك في dashboard" }
                        p.col-p { "عند كل اشتراك، يظهر في " a href="https://intel.tkawen.com/" { "intel.tkawen.com" } " مباشرة مع مصدر الزيارة (موقع الشريك)." }
                    }
                    section.col {
                        h2 { "الأمان والخصوصية" }
                        ul.bullets {
                            li { strong { "HTTPS فقط" } " — لا يعمل على HTTP" }
                            li { strong { "Rate-limited" } " — 5 محاولات / دقيقة" }
                            li { strong { "Honeypot" } " — يحارب bots تلقائياً" }
                            li { strong { "Origin-checked" } " — يقبل فقط الـ origins الموثوقة" }
                        }
                    }
                }
                footer {
                    "أدوات الإضافة من "
                    a href="https://tkawen.com" { "TKAWEN" }
                    " — مجانية، مستقرّة، مدعومة"
                }
            }
        }
    };

    Html(body.into_string()).into_response()
}

fn directory_css() -> &'static str {
    r##"
    :root{--bg:#020617;--card:rgba(15,23,42,.72);--border:rgba(148,163,184,.14);
      --text:#f8fafc;--muted:#94a3b8;--dim:#475569;--b-front-1:#93c5fd;--b-front-2:#60a5fa;--b-back-1:#3b82f6;--b-back-2:#1d4ed8}
    *,*::before,*::after{box-sizing:border-box}
    body{margin:0;min-height:100vh;color:var(--text);
      font-family:'Inter','Cairo',-apple-system,sans-serif;
      letter-spacing:-.01em;line-height:1.7;direction:rtl;text-align:right;
      background:radial-gradient(ellipse 80% 60% at 15% -10%,rgba(59,130,246,.14),transparent 55%),var(--bg);
      -webkit-font-smoothing:antialiased}
    .lat{font-family:'Inter',sans-serif;direction:ltr}
    a{color:var(--b-front-2);text-decoration:none;transition:color .12s}
    a:hover{color:var(--b-front-1)}

    .topbar{padding:22px 28px;display:flex;align-items:center;justify-content:space-between;direction:ltr;border-bottom:1px solid rgba(148,163,184,.06)}
    .brand-row{display:flex;align-items:center;gap:12px;text-decoration:none}
    .tkw-mark{width:28px;height:28px}
    .brand-wm{font-family:'Inter',sans-serif;font-weight:900;font-size:18px;letter-spacing:-.05em;color:#fff}
    .brand-sub{color:var(--muted);font-weight:500;font-size:13px}
    .top-link{color:var(--muted);font-size:13px;font-weight:500}

    .hero{max-width:760px;margin:0 auto;padding:48px 24px 18px;text-align:center}
    .eyebrow{display:inline-flex;align-items:center;gap:8px;padding:6px 14px;
      background:rgba(96,165,250,.10);border:1px solid rgba(96,165,250,.22);
      color:var(--b-front-2);border-radius:999px;font-size:11px;font-weight:700;
      letter-spacing:.10em;margin-bottom:22px;text-transform:uppercase;font-family:'Inter',sans-serif;direction:ltr}
    .dot{width:6px;height:6px;border-radius:50%;background:var(--b-front-1)}
    h1{font-family:'Inter','Cairo',sans-serif;margin:0 0 16px;font-size:clamp(28px,4.5vw,40px);
      font-weight:900;line-height:1.18;letter-spacing:-.035em;
      background:linear-gradient(180deg,#fff 0%,#cbd5e1 95%);
      -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
    h1 .accent{background:linear-gradient(135deg,var(--b-front-1) 0%,var(--b-back-1) 100%);
      -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
    .lede{color:var(--muted);font-size:15.5px;max-width:540px;margin:0 auto;line-height:1.7}

    main{max-width:980px;margin:0 auto;padding:28px 24px 40px}
    .col{background:linear-gradient(180deg,rgba(15,23,42,.78) 0%,rgba(15,23,42,.55) 100%);
      border:1px solid var(--border);border-radius:14px;padding:26px;margin-bottom:20px;backdrop-filter:blur(8px)}
    .col h2{margin:0 0 12px;font-size:18px;font-weight:800;letter-spacing:-.01em}
    .col-p{margin:0 0 14px;color:var(--muted);font-size:14px;line-height:1.7}
    .grid-2{display:grid;grid-template-columns:1fr 1fr;gap:20px;margin-bottom:20px}
    @media (max-width:680px){.grid-2{grid-template-columns:1fr}}

    .demo-box{border:1px dashed var(--border);border-radius:10px;padding:10px;background:rgba(2,6,23,.4);margin-bottom:14px}

    .snippet-h{font-weight:700;font-size:12px;color:var(--muted);margin:14px 0 8px;letter-spacing:.04em;text-transform:uppercase}
    pre{background:#0a0f1c;color:#e2e8f0;padding:18px 20px;border-radius:10px;overflow-x:auto;
      font-family:'JetBrains Mono',monospace;font-size:12.5px;direction:ltr;line-height:1.7;border:1px solid var(--border)}
    pre code{font-family:inherit}
    .hl{color:var(--b-front-1)}

    .feat{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:10px;margin-top:8px}
    .feat-item{padding:11px 14px;background:rgba(2,6,23,.45);border:1px solid var(--border);
      border-radius:9px;font-size:12.5px;color:var(--muted);direction:ltr;text-align:right}
    .feat-item strong{display:block;color:#fff;margin-bottom:3px;font-weight:700;font-family:'JetBrains Mono',monospace;font-size:11px}

    .bullets{margin:0;padding-inline-start:22px;color:var(--muted);font-size:14px}
    .bullets li{margin:6px 0;line-height:1.7}
    .bullets strong{color:#fff}

    footer{padding:30px;text-align:center;color:var(--dim);font-size:12px;border-top:1px solid rgba(148,163,184,.06)}
    "##
}
