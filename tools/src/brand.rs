//! Shared TKAWEN brand v3 assets + CSS + page chrome.
//! Source of truth: D:\F\tkawen-brand\parent\tkawen-mark.svg + tokens/colors.css

use maud::{html, Markup, PreEscaped, DOCTYPE};

pub const TKAWEN_MARK: &str = r##"<svg viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" fill="none" role="img" aria-label="TKAWEN" class="tkw-mark">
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

pub const ARROW_LEFT: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/></svg>"##;

/// Shared CSS — uses ONLY tokens from D:\F\tkawen-brand\tokens\.
/// NO improvisation. Blue spectrum only.
pub const CSS: &str = r##"
:root{
  /* Neutrals (slate scale) */
  --n0:#fff;--n50:#f8fafc;--n100:#f1f5f9;--n200:#e2e8f0;--n300:#cbd5e1;
  --n400:#94a3b8;--n500:#64748b;--n600:#475569;--n700:#334155;
  --n800:#1e293b;--n900:#0f172a;--n950:#020617;

  /* TKAWEN parent brand — BLUE spectrum only */
  --b-ink:#1d4ed8;
  --b-back-1:#3b82f6;--b-back-2:#1d4ed8;--b-back-3:#0c1a3d;
  --b-front-1:#93c5fd;--b-front-2:#60a5fa;--b-front-3:#1e3a8a;

  /* Surface (dark theme) */
  --bg:#020617;--card:rgba(15,23,42,.72);--card-2:rgba(15,23,42,.5);
  --border:rgba(148,163,184,.14);--border-strong:rgba(96,165,250,.32);
  --text:#f8fafc;--muted:#94a3b8;--dim:#475569;

  /* Semantic (sanctioned per brand v3) */
  --success:#10b981;--success-bg:rgba(16,185,129,.1);
  --warning:#f59e0b;--warning-bg:rgba(245,158,11,.1);
  --error:#ef4444;--error-bg:rgba(239,68,68,.1);
}

*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%;text-rendering:optimizeLegibility}
body{margin:0;min-height:100vh;color:var(--text);
  font-family:'Inter','Cairo',-apple-system,BlinkMacSystemFont,'Segoe UI',system-ui,sans-serif;
  font-feature-settings:"cv11","ss03","cv02";
  letter-spacing:-.01em;line-height:1.5;
  background:
    radial-gradient(ellipse 80% 60% at 15% -10%,rgba(59,130,246,.14),transparent 55%),
    radial-gradient(ellipse 60% 40% at 95% 100%,rgba(29,78,216,.10),transparent 55%),
    radial-gradient(ellipse 50% 30% at 50% 50%,rgba(96,165,250,.04),transparent 65%),
    var(--bg);
  background-attachment:fixed;
  -webkit-font-smoothing:antialiased;-moz-osx-font-smoothing:grayscale;
  direction:rtl;text-align:right;
  overflow-x:hidden;
}
:lang(en),.lat{font-family:'Inter',sans-serif;direction:ltr;unicode-bidi:embed}
.mono{font-family:'JetBrains Mono','SF Mono',Consolas,monospace}
::selection{background:rgba(96,165,250,.35);color:#fff}

a{color:var(--b-front-2);text-decoration:none;transition:color .12s}
a:hover{color:var(--b-front-1)}

.tkw-mark{display:block;width:28px;height:28px;flex-shrink:0}
.tkw-mark-lg{width:44px;height:44px}
.tkw-mark-sm{width:22px;height:22px}

.topbar{padding:22px 28px;display:flex;align-items:center;justify-content:space-between;
  direction:ltr;text-align:left;border-bottom:1px solid rgba(148,163,184,.06)}
.brand-row{display:flex;align-items:center;gap:12px;text-decoration:none}
.brand-wordmark{font-family:'Inter',sans-serif;font-weight:900;font-size:18px;
  letter-spacing:-.05em;color:#fff}
.brand-sub{color:var(--muted);font-weight:500;font-size:13px;margin-inline-start:2px}
.top-link{color:var(--muted);font-size:13px;text-decoration:none;font-weight:500;
  display:inline-flex;align-items:center;gap:6px;transition:color .15s}
.top-link:hover{color:#fff}

.hero{max-width:760px;margin:0 auto;padding:48px 24px 18px;text-align:center}
.eyebrow{display:inline-flex;align-items:center;gap:8px;padding:6px 14px;
  background:rgba(96,165,250,.10);border:1px solid rgba(96,165,250,.22);
  color:var(--b-front-2);border-radius:999px;font-size:11px;font-weight:700;
  letter-spacing:.10em;margin-bottom:22px;text-transform:uppercase;
  font-family:'Inter',sans-serif;direction:ltr}
.eyebrow .pulse{width:6px;height:6px;border-radius:50%;background:var(--b-front-1);
  box-shadow:0 0 0 0 rgba(147,197,253,.6);animation:eyepulse 2.4s infinite}
@keyframes eyepulse{
  0%,100%{box-shadow:0 0 0 0 rgba(147,197,253,.6)}
  50%{box-shadow:0 0 0 8px rgba(147,197,253,0)}
}

h1{font-family:'Inter','Cairo',sans-serif;margin:0 0 16px;
  font-size:clamp(28px,4.5vw,42px);font-weight:900;line-height:1.18;letter-spacing:-.035em;
  background:linear-gradient(180deg,#fff 0%,#cbd5e1 95%);
  -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
h1 .accent{
  background:linear-gradient(135deg,var(--b-front-1) 0%,var(--b-back-1) 100%);
  -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
.lede{color:var(--muted);font-size:16px;max-width:540px;margin:0 auto;line-height:1.7}

main.wrap{max-width:680px;margin:0 auto;padding:28px 24px 48px}
.card{background:linear-gradient(180deg,rgba(15,23,42,.78) 0%,rgba(15,23,42,.55) 100%);
  border:1px solid var(--border);border-radius:16px;padding:26px;
  backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px);margin-bottom:18px}
.card-2-grid{display:grid;grid-template-columns:1fr 1fr;gap:14px}
@media (max-width:520px){.card-2-grid{grid-template-columns:1fr}}

label{display:block;font-size:11px;color:var(--muted);margin-bottom:7px;font-weight:600;
  letter-spacing:.05em;text-transform:uppercase;font-family:'Inter',sans-serif}
input,select{width:100%;padding:13px 16px;font-size:15px;
  background:rgba(2,6,23,.7);border:1px solid var(--border);color:var(--text);
  border-radius:10px;outline:none;font-family:inherit;transition:border-color .15s,box-shadow .15s}
input:hover,select:hover{border-color:rgba(148,163,184,.25)}
input:focus,select:focus{border-color:var(--b-back-1);
  background:rgba(2,6,23,.9);box-shadow:0 0 0 3px rgba(59,130,246,.18)}
input.lat-input{font-family:'JetBrains Mono',monospace;direction:ltr;text-align:left;letter-spacing:.005em}
select{appearance:none;-webkit-appearance:none;
  background-image:linear-gradient(45deg,transparent 50%,var(--muted) 50%),linear-gradient(135deg,var(--muted) 50%,transparent 50%);
  background-position:calc(100% - 18px) 50%,calc(100% - 13px) 50%;
  background-size:5px 5px,5px 5px;background-repeat:no-repeat;padding-inline-end:36px}

.cta{width:100%;margin-top:10px;padding:16px;border:0;border-radius:12px;
  background:linear-gradient(135deg,var(--b-back-1) 0%,var(--b-back-2) 100%);
  color:#fff;font-size:15px;font-weight:800;cursor:pointer;font-family:inherit;
  letter-spacing:-.01em;transition:transform .15s,box-shadow .18s;
  position:relative;overflow:hidden;
  box-shadow:0 8px 22px -8px rgba(29,78,216,.5)}
.cta::before{content:"";position:absolute;inset:0;
  background:linear-gradient(135deg,var(--b-front-2) 0%,var(--b-back-1) 100%);
  opacity:0;transition:opacity .25s}
.cta:hover::before{opacity:1}
.cta:hover{transform:translateY(-1px);box-shadow:0 16px 32px -10px rgba(29,78,216,.7)}
.cta>*{position:relative;z-index:1}

/* Mode toggle (segmented) */
.toggle{display:grid;grid-template-columns:1fr 1fr;gap:6px;padding:5px;
  background:rgba(2,6,23,.6);border:1px solid var(--border);border-radius:12px}
.toggle label{margin:0;cursor:pointer;text-align:center;padding:0;border-radius:8px;
  transition:all .15s;color:var(--muted);font-size:13px;font-weight:600;background:transparent;
  text-transform:none;letter-spacing:0}
.toggle input{display:none}
.toggle input:checked + span{background:var(--b-back-2);color:#fff;
  box-shadow:0 4px 12px -4px rgba(29,78,216,.5)}
.toggle label span{display:block;padding:10px 14px;border-radius:8px;transition:all .15s}

/* Result card */
.result{margin-top:20px;padding:24px 26px;border-radius:16px;
  background:linear-gradient(135deg,rgba(59,130,246,.08),rgba(15,23,42,.65));
  border:1px solid rgba(96,165,250,.32)}
.result-h{font-size:11px;color:var(--b-front-2);font-weight:700;letter-spacing:.08em;
  text-transform:uppercase;margin-bottom:8px;font-family:'Inter',sans-serif;direction:ltr;text-align:right}
.result-main{font-size:clamp(36px,5vw,52px);font-weight:900;color:#fff;
  line-height:1;letter-spacing:-.04em;font-family:'Inter',sans-serif;direction:ltr;text-align:right;
  display:flex;align-items:baseline;gap:10px;justify-content:flex-end}
.result-cur{font-size:.42em;color:var(--b-front-1);font-weight:700;letter-spacing:0}
.result-sub{color:var(--muted);font-size:13px;margin-top:6px}
.result-rows{margin-top:18px;padding-top:18px;border-top:1px dashed rgba(96,165,250,.18)}
.result-row{display:flex;justify-content:space-between;padding:5px 0;font-size:13px;color:var(--muted)}
.result-row b{color:var(--text);font-family:'JetBrains Mono',monospace;font-weight:700}

/* Promo card (drives to /try/) */
.promo{margin-top:24px;padding:26px;text-align:center;
  background:linear-gradient(135deg,var(--b-back-2) 0%,var(--b-back-3) 100%);
  border-radius:16px;color:#fff;overflow:hidden;position:relative}
.promo h3{margin:0 0 8px;font-size:17px;font-weight:800;letter-spacing:-.01em}
.promo p{margin:0 0 16px;color:rgba(255,255,255,.7);font-size:13px;line-height:1.6}
.promo a{display:inline-flex;align-items:center;gap:8px;background:#fff;color:var(--b-back-2);
  padding:11px 22px;border-radius:10px;font-weight:800;font-size:13px;
  transition:transform .15s;text-decoration:none}
.promo a:hover{transform:translateY(-1px)}

footer.foot{padding:30px 24px;text-align:center;color:var(--dim);font-size:11px;
  border-top:1px solid rgba(148,163,184,.06);font-family:'Inter',sans-serif;direction:ltr}
"##;

/// Standard page chrome — header + main + footer.
pub fn page(title: &str, og_desc: &str, canonical_path: &str, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                meta name="color-scheme" content="dark";
                meta name="theme-color" content="#020617";
                meta name="description" content=(og_desc);
                title { (title) }
                link rel="canonical" href={ "https://tools.tkawen.com" (canonical_path) };
                link rel="icon" type="image/svg+xml" href="https://brand.tkawen.com/parent/tkawen-mark.svg";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800;900&family=Cairo:wght@400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;700&display=swap";
                meta property="og:title" content=(title);
                meta property="og:description" content=(og_desc);
                meta property="og:type" content="website";
                meta property="og:locale" content="ar_DZ";
                meta property="og:image" content="https://brand.tkawen.com/exports/tkawen/og-default.png";
                style { (PreEscaped(CSS)) }
            }
            body {
                header.topbar {
                    a.brand-row href="https://tkawen.com" {
                        (PreEscaped(TKAWEN_MARK))
                        span.brand-wordmark { "tkawen" }
                        span.brand-sub { "· أدوات" }
                    }
                    a.top-link href="https://tools.tkawen.com" {
                        "كل الأدوات"
                    }
                }
                (body)
                footer.foot {
                    "© 2026 TKAWEN · "
                    a href="https://brand.tkawen.com" { "brand" }
                    " · "
                    a href="https://tkawen.com" { "tkawen.com" }
                }
            }
        }
    }
}

/// "Promo" CTA card at the bottom of each tool — drives to /try/.
pub fn promo_card(tool: &str) -> Markup {
    html! {
        section.promo {
            h3 { "هذه الأداة مدمجة في MyStoq تلقائياً" }
            p { "افتح متجرك مع كل أدوات TKAWEN في مكان واحد — 90 يوم مجاناً." }
            a href={ "https://try.tkawen.com/?p=mystoq&utm_source=tools-" (tool) "&utm_medium=tool" } {
                "جرّب MyStoq"
                (PreEscaped(ARROW_LEFT))
            }
        }
    }
}
