//! Maud template for try.tkawen.com — OFFICIAL TKAWEN brand v3 only.
//! Mark embedded from D:\F\tkawen-brand\parent\tkawen-mark.svg
//! Palette from D:\F\tkawen-brand\tokens\colors.css (blue spectrum only, NO gold).

use crate::PageQuery;
use maud::{html, Markup, PreEscaped, DOCTYPE};

/// Official TKAWEN parent mark — 3-layer geometric, blue gradient spectrum.
/// Source: D:\F\tkawen-brand\parent\tkawen-mark.svg (do NOT alter).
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
/* ═════════════ TKAWEN brand v3 tokens (canonical) ═════════════ */
:root{
  /* Neutrals */
  --tkw-neutral-0:#fff;--tkw-neutral-50:#f8fafc;--tkw-neutral-100:#f1f5f9;
  --tkw-neutral-200:#e2e8f0;--tkw-neutral-300:#cbd5e1;--tkw-neutral-400:#94a3b8;
  --tkw-neutral-500:#64748b;--tkw-neutral-600:#475569;--tkw-neutral-700:#334155;
  --tkw-neutral-800:#1e293b;--tkw-neutral-900:#0f172a;--tkw-neutral-950:#020617;

  /* TKAWEN parent brand (BLUE spectrum — only sanctioned colors) */
  --tkw-brand-ink:#1d4ed8;
  --tkw-brand-back-1:#3b82f6;
  --tkw-brand-back-2:#1d4ed8;
  --tkw-brand-back-3:#0c1a3d;
  --tkw-brand-front-1:#93c5fd;
  --tkw-brand-front-2:#60a5fa;
  --tkw-brand-front-3:#1e3a8a;

  /* Surface (dark theme) */
  --bg:#020617;
  --bg-2:#0f172a;
  --card:rgba(15,23,42,.72);
  --border:rgba(148,163,184,.14);
  --border-strong:rgba(96,165,250,.32);
  --text:#f8fafc;
  --muted:#94a3b8;
  --dim:#475569;
}

*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%;text-rendering:optimizeLegibility}
body{margin:0;min-height:100vh;color:var(--text);
  font-family:'Inter','Cairo',-apple-system,BlinkMacSystemFont,'Segoe UI',system-ui,sans-serif;
  font-feature-settings:"cv11","ss03","cv02","ss01";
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

/* TKAWEN parent mark sizing */
.tkw-mark{display:block;width:28px;height:28px;flex-shrink:0}
.tkw-mark-lg{width:44px;height:44px}
.tkw-mark-sm{width:20px;height:20px}

/* Top brand bar */
.topbar{padding:22px 28px;display:flex;align-items:center;justify-content:space-between;
  direction:ltr;text-align:left;border-bottom:1px solid rgba(148,163,184,.06)}
.brand-row{display:flex;align-items:center;gap:12px;text-decoration:none}
.brand-wordmark{font-family:'Inter',sans-serif;font-weight:900;font-size:18px;
  letter-spacing:-.05em;color:#fff}
.brand-sub{color:var(--muted);font-weight:500;font-size:13px;letter-spacing:0;margin-inline-start:2px}
.top-link{color:var(--muted);font-size:13px;text-decoration:none;font-weight:500;
  display:inline-flex;align-items:center;gap:6px;transition:color .15s}
.top-link:hover{color:#fff}
.top-link-arrow{transition:transform .15s}
.top-link:hover .top-link-arrow{transform:translateX(-3px)}

/* Hero */
.hero{max-width:760px;margin:0 auto;padding:48px 24px 20px;text-align:center;direction:rtl}
.eyebrow{display:inline-flex;align-items:center;gap:8px;padding:6px 14px;
  background:rgba(96,165,250,.10);border:1px solid rgba(96,165,250,.22);
  color:var(--tkw-brand-front-2);
  border-radius:999px;font-size:11px;font-weight:700;letter-spacing:.10em;
  margin-bottom:22px;text-transform:uppercase;font-family:'Inter',sans-serif;direction:ltr}
.eyebrow .pulse{width:6px;height:6px;border-radius:50%;background:var(--tkw-brand-front-1);
  box-shadow:0 0 0 0 rgba(147,197,253,.6);animation:eyepulse 2.4s infinite}
@keyframes eyepulse{
  0%,100%{box-shadow:0 0 0 0 rgba(147,197,253,.6)}
  50%{box-shadow:0 0 0 8px rgba(147,197,253,0)}
}

h1{font-family:'Inter','Cairo',sans-serif;margin:0 0 16px;
  font-size:clamp(32px,5vw,52px);font-weight:900;line-height:1.1;letter-spacing:-.04em;
  background:linear-gradient(180deg,#fff 0%,#cbd5e1 95%);
  -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
h1 .accent{
  background:linear-gradient(135deg,var(--tkw-brand-front-1) 0%,var(--tkw-brand-back-1) 100%);
  -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;
  font-weight:900;letter-spacing:-.05em;font-family:'Inter',sans-serif;display:inline-block}
.lede{color:var(--muted);font-size:16px;max-width:520px;margin:0 auto;line-height:1.7;font-weight:400}

/* Product picker */
.products{max-width:1020px;margin:36px auto 28px;padding:0 24px;
  display:grid;gap:14px;grid-template-columns:repeat(auto-fit,minmax(230px,1fr))}
.product{position:relative;cursor:pointer;text-align:right;overflow:hidden;
  background:linear-gradient(180deg,rgba(15,23,42,.72) 0%,rgba(15,23,42,.55) 100%);
  border:1.5px solid var(--border);border-radius:16px;padding:24px 22px;
  transition:transform .18s cubic-bezier(.2,.7,.3,1),border-color .2s,background .2s,box-shadow .25s;
  backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px);
  display:flex;flex-direction:column;gap:6px}
.product:hover{transform:translateY(-3px);border-color:var(--border-strong);
  box-shadow:0 18px 40px -16px rgba(59,130,246,.18)}
.product input[type=radio]{position:absolute;opacity:0;pointer-events:none}
.product:has(input:checked){border-color:var(--tkw-brand-back-1);
  background:linear-gradient(180deg,rgba(59,130,246,.13) 0%,rgba(15,23,42,.55) 100%);
  box-shadow:0 0 0 1px var(--tkw-brand-back-1),0 18px 40px -12px rgba(59,130,246,.32)}
.product-mark{margin-bottom:12px}
.product-name{font-family:'Inter','Cairo',sans-serif;font-weight:800;font-size:18px;
  letter-spacing:-.02em;color:var(--text)}
.product-desc{color:var(--muted);font-size:12.5px;line-height:1.65;font-weight:400}
.product-tag{position:absolute;top:14px;left:14px;padding:4px 10px;border-radius:6px;
  font-size:10px;font-weight:700;letter-spacing:.05em;
  background:rgba(96,165,250,.14);color:var(--tkw-brand-front-2);
  border:1px solid rgba(96,165,250,.24);font-family:'Inter',sans-serif;direction:ltr;
  text-transform:uppercase}
.product:has(input:checked) .product-tag{background:var(--tkw-brand-back-2);color:#fff;border-color:transparent}

/* Form */
.form-wrap{max-width:520px;margin:0 auto;padding:0 24px}
.form-card{background:linear-gradient(180deg,rgba(15,23,42,.78) 0%,rgba(15,23,42,.6) 100%);
  border:1px solid var(--border);border-radius:18px;padding:28px;
  backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px)}
.form-row{margin-bottom:16px}
.form-row.cols-2{display:grid;grid-template-columns:1fr 1fr;gap:12px}
@media (max-width:520px){.form-row.cols-2{grid-template-columns:1fr}}
label{display:block;font-size:11px;color:var(--muted);margin-bottom:7px;font-weight:600;
  letter-spacing:.05em;text-transform:uppercase;font-family:'Inter',sans-serif;direction:ltr;text-align:right}
:lang(ar) label{direction:rtl}
input,select{width:100%;padding:13px 16px;font-size:15px;
  background:rgba(2,6,23,.7);border:1px solid var(--border);color:var(--text);
  border-radius:10px;outline:none;font-family:inherit;line-height:1.4;
  transition:border-color .15s,background .15s,box-shadow .15s}
input:hover,select:hover{border-color:rgba(148,163,184,.25)}
input:focus,select:focus{border-color:var(--tkw-brand-back-1);
  background:rgba(2,6,23,.9);box-shadow:0 0 0 3px rgba(59,130,246,.18)}
input.lat-input{font-family:'Inter',sans-serif;direction:ltr;text-align:left;letter-spacing:.005em}
select{appearance:none;-webkit-appearance:none;
  background-image:linear-gradient(45deg,transparent 50%,var(--muted) 50%),linear-gradient(135deg,var(--muted) 50%,transparent 50%);
  background-position:calc(100% - 18px) 50%,calc(100% - 13px) 50%;
  background-size:5px 5px,5px 5px;background-repeat:no-repeat;padding-inline-end:36px}
.trap{position:absolute;left:-9999px;visibility:hidden}

.submit-btn{width:100%;margin-top:10px;padding:16px;border:0;border-radius:12px;
  background:linear-gradient(135deg,var(--tkw-brand-back-1) 0%,var(--tkw-brand-back-2) 100%);
  color:#fff;font-size:15px;font-weight:800;cursor:pointer;font-family:inherit;
  letter-spacing:-.01em;
  transition:transform .15s,box-shadow .18s;
  position:relative;overflow:hidden;
  box-shadow:0 8px 22px -8px rgba(29,78,216,.5)}
.submit-btn::before{content:"";position:absolute;inset:0;
  background:linear-gradient(135deg,var(--tkw-brand-front-2) 0%,var(--tkw-brand-back-1) 100%);
  opacity:0;transition:opacity .25s}
.submit-btn:hover::before{opacity:1}
.submit-btn:hover{transform:translateY(-1px);box-shadow:0 16px 32px -10px rgba(29,78,216,.7)}
.submit-btn span{position:relative;z-index:1;display:inline-flex;align-items:center;gap:8px}
.submit-btn svg{width:18px;height:18px}

.trust-row{margin-top:18px;display:flex;justify-content:center;gap:20px;font-size:11px;
  color:var(--dim);flex-wrap:wrap;font-family:'Inter',sans-serif;direction:rtl}
.trust-row span{display:inline-flex;align-items:center;gap:6px}
.trust-row span::before{content:"";width:5px;height:5px;border-radius:50%;
  background:var(--tkw-brand-front-1);box-shadow:0 0 6px rgba(147,197,253,.55)}

.meta-bar{max-width:760px;margin:40px auto 0;padding:0 24px;text-align:center;font-size:13px;
  color:var(--dim);font-family:'Inter','Cairo',sans-serif}
.meta-bar strong{color:var(--text);font-family:'JetBrains Mono',monospace;
  font-weight:700;font-size:14px;margin-inline:4px}

footer{margin-top:60px;padding:24px;text-align:center;color:var(--dim);
  font-size:11px;border-top:1px solid rgba(148,163,184,.06);font-family:'Inter',sans-serif;direction:ltr}
footer a{color:var(--muted);text-decoration:none;transition:color .15s}
footer a:hover{color:#fff}

@media (max-width:600px){
  .hero{padding:32px 20px 12px}
  .topbar{padding:16px 20px}
  .form-card{padding:22px 18px}
}
"##;

pub fn page(q: &PageQuery) -> Markup {
    let pre_email = q.email.as_deref().unwrap_or("");
    let pre_name = q.name.as_deref().unwrap_or("");
    let pre_product = q.p.as_deref().unwrap_or("mystoq");

    let ref_val = q.ref_.as_deref().unwrap_or("");
    let utm_src = q.utm_source.as_deref().unwrap_or("");
    let utm_med = q.utm_medium.as_deref().unwrap_or("");
    let utm_camp = q.utm_campaign.as_deref().unwrap_or("");
    let utm_cont = q.utm_content.as_deref().unwrap_or("");

    html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                meta name="color-scheme" content="dark";
                meta name="theme-color" content="#020617";
                meta name="description" content="ابدأ مع TKAWEN في 30 ثانية — اختر منتجك واحصل على وصول مجاني فوري";
                title { "TKAWEN · ابدأ في 30 ثانية" }
                link rel="canonical" href="https://try.tkawen.com/";
                link rel="icon" type="image/svg+xml" href="https://brand.tkawen.com/parent/tkawen-mark.svg";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800;900&family=Cairo:wght@400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;700&display=swap";
                meta property="og:title" content="TKAWEN · ابدأ في 30 ثانية";
                meta property="og:description" content="اختر منتجك واحصل على وصول مجاني فوري";
                meta property="og:type" content="website";
                meta property="og:url" content="https://try.tkawen.com/";
                meta property="og:locale" content="ar_DZ";
                meta property="og:image" content="https://brand.tkawen.com/exports/tkawen/og-default.png";
                style { (PreEscaped(CSS)) }
            }
            body {
                header.topbar {
                    a.brand-row href="https://tkawen.com" {
                        (PreEscaped(TKAWEN_MARK))
                        span.brand-wordmark { "tkawen" }
                        span.brand-sub { "· try" }
                    }
                    a.top-link href="https://tkawen.com" {
                        span.top-link-arrow { "←" }
                        span { "tkawen.com" }
                    }
                }

                section.hero {
                    span.eyebrow {
                        span.pulse {}
                        span { "ابدأ في 30 ثانية" }
                    }
                    h1 { "اختر منتجك من " span.accent { "TKAWEN" } }
                    p.lede { "منصة جزائرية متكاملة — اختر ما يهمك، ونحن نجهز لك حسابك الآن." }
                }

                form method="post" action="/" id="signup" {
                    div.products role="radiogroup" aria-label="اختر منتجك" {
                        @for (slug, mark_svg, name, desc, tag) in PRODUCTS {
                            label.product {
                                input type="radio" name="product" value=(slug) checked[*slug == pre_product];
                                span.product-tag { (tag) }
                                div.product-mark { (PreEscaped(*mark_svg)) }
                                div.product-name { (name) }
                                div.product-desc { (desc) }
                            }
                        }
                    }

                    div.form-wrap {
                        div.form-card {
                            div.form-row {
                                label for="email" { "البريد الإلكتروني *" }
                                input type="email" id="email" name="email" required
                                    class="lat-input" autocomplete="email"
                                    value=(pre_email) placeholder="you@example.com";
                            }
                            div.form-row.cols-2 {
                                div {
                                    label for="name" { "الاسم" }
                                    input type="text" id="name" name="name" autocomplete="given-name"
                                        value=(pre_name) placeholder="يعقوب";
                                }
                                div {
                                    label for="phone" { "الهاتف" }
                                    input type="tel" id="phone" name="phone" class="lat-input"
                                        autocomplete="tel"
                                        pattern="0[567][0-9]{8}" placeholder="0555 123 456";
                                }
                            }
                            div.form-row {
                                label for="wilaya" { "الولاية (اختياري)" }
                                select id="wilaya" name="wilaya" {
                                    option value="" { "— اختر ولايتك —" }
                                    @for (id, name) in WILAYAS {
                                        option value=(id) { (id) " · " (name) }
                                    }
                                }
                            }

                            input type="text" name="trap" class="trap" tabindex="-1" autocomplete="off" aria-hidden="true";
                            input type="hidden" name="ref" value=(ref_val);
                            input type="hidden" name="utm_source" value=(if utm_src.is_empty() { "try-portal" } else { utm_src });
                            input type="hidden" name="utm_medium" value=(if utm_med.is_empty() { "direct" } else { utm_med });
                            input type="hidden" name="utm_campaign" value=(utm_camp);
                            input type="hidden" name="utm_content" value=(utm_cont);

                            button type="submit" class="submit-btn" {
                                span {
                                    "افتح حسابي مجاناً"
                                    (PreEscaped(r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/></svg>"##))
                                }
                            }

                            div.trust-row {
                                span { "بدون بطاقة بنكية" }
                                span { "إلغاء أي وقت" }
                                span { "دعم بالعربية" }
                            }
                        }
                    }
                }

                div.meta-bar {
                    "انضممت بعد " strong { "3,827" } " عضو في عائلة TKAWEN"
                }

                footer {
                    "© 2026 TKAWEN · "
                    a href="https://brand.tkawen.com" { "brand" }
                    " · "
                    a href="https://tkawen.com" { "tkawen.com" }
                }

                script {
                    (PreEscaped(r#"
                    document.querySelectorAll('.product').forEach(p => {
                      p.addEventListener('click', e => {
                        if (e.target.tagName !== 'INPUT') {
                          const r = p.querySelector('input[type=radio]');
                          if (r) { r.checked = true; r.dispatchEvent(new Event('change', {bubbles:true})); }
                        }
                      });
                    });
                    fetch('https://tkawen.online/intel/capture.php?event=1', {
                      method:'POST',
                      headers:{'Content-Type':'application/json'},
                      credentials:'include',
                      body: JSON.stringify({
                        kind: 'pageview',
                        source: 'try-portal-rust',
                        page: '/',
                        referrer: document.referrer,
                      }),
                    }).catch(() => {});
                    "#))
                }
            }
        }
    }
}

// ─── Product catalogue — each gets its own product mark (from brand kit) ──
// Marks below use TKAWEN parent geometry but tinted per-product per brand v3.
// IDEALLY load from D:\F\tkawen-brand\products\<slug>\mark.svg at build time;
// for now embed simplified per-product marks matching the parent structure.
const PRODUCTS: &[(&str, &str, &str, &str, &str)] = &[
    ("mystoq",
     r##"<svg viewBox="0 0 40 40" class="tkw-mark tkw-mark-lg" xmlns="http://www.w3.org/2000/svg" fill="none" role="img" aria-label="MyStoq">
       <defs>
         <linearGradient id="ms-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#34d399"/><stop offset="50%" stop-color="#059669"/><stop offset="100%" stop-color="#022c22"/></linearGradient>
         <linearGradient id="ms-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#6ee7b7"/><stop offset="50%" stop-color="#34d399"/><stop offset="100%" stop-color="#047857"/></linearGradient>
         <linearGradient id="ms-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#a7f3d0"/><stop offset="50%" stop-color="#6ee7b7"/><stop offset="100%" stop-color="#065f46"/></linearGradient>
       </defs>
       <rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#ms-b)"/>
       <rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#ms-m)"/>
       <rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#ms-f)"/>
     </svg>"##,
     "MyStoq",
     "متجر إلكتروني · WhatsApp · Yalidine · Edahabia",
     "90 يوم مجاناً"),
    ("liqaa",
     r##"<svg viewBox="0 0 40 40" class="tkw-mark tkw-mark-lg" xmlns="http://www.w3.org/2000/svg" fill="none" role="img" aria-label="LIQAA">
       <defs>
         <linearGradient id="lq-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#a78bfa"/><stop offset="50%" stop-color="#7c3aed"/><stop offset="100%" stop-color="#1e1b4b"/></linearGradient>
         <linearGradient id="lq-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#c4b5fd"/><stop offset="50%" stop-color="#a78bfa"/><stop offset="100%" stop-color="#5b21b6"/></linearGradient>
         <linearGradient id="lq-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#ddd6fe"/><stop offset="50%" stop-color="#c4b5fd"/><stop offset="100%" stop-color="#4c1d95"/></linearGradient>
       </defs>
       <rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#lq-b)"/>
       <rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#lq-m)"/>
       <rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#lq-f)"/>
     </svg>"##,
     "LIQAA Meet",
     "اجتماعات فيديو · بديل Zoom · مفتوح المصدر",
     "مجاني"),
    ("certify",
     r##"<svg viewBox="0 0 40 40" class="tkw-mark tkw-mark-lg" xmlns="http://www.w3.org/2000/svg" fill="none" role="img" aria-label="Certify">
       <defs>
         <linearGradient id="cr-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#f472b6"/><stop offset="50%" stop-color="#db2777"/><stop offset="100%" stop-color="#500724"/></linearGradient>
         <linearGradient id="cr-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#f9a8d4"/><stop offset="50%" stop-color="#f472b6"/><stop offset="100%" stop-color="#9d174d"/></linearGradient>
         <linearGradient id="cr-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#fbcfe8"/><stop offset="50%" stop-color="#f9a8d4"/><stop offset="100%" stop-color="#831843"/></linearGradient>
       </defs>
       <rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#cr-b)"/>
       <rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#cr-m)"/>
       <rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#cr-f)"/>
     </svg>"##,
     "AlgeriaCertify",
     "شهادات تكوينية · تحقق فوري · بلوكتشين",
     "من 0 دج"),
    ("all",
     r##"<svg viewBox="0 0 40 40" class="tkw-mark tkw-mark-lg" xmlns="http://www.w3.org/2000/svg" fill="none" role="img" aria-label="TKAWEN parent">
       <defs>
         <linearGradient id="pa-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="50%" stop-color="#1d4ed8"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient>
         <linearGradient id="pa-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="50%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#1e40af"/></linearGradient>
         <linearGradient id="pa-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="50%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient>
       </defs>
       <rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#pa-b)"/>
       <rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#pa-m)"/>
       <rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#pa-f)"/>
     </svg>"##,
     "جميع المنتجات",
     "حساب موحّد · فاتورة واحدة · دخول واحد",
     "الكل"),
];

const WILAYAS: &[(u8, &str)] = &[
    (1, "أدرار"), (2, "الشلف"), (3, "الأغواط"), (4, "أم البواقي"), (5, "باتنة"),
    (6, "بجاية"), (7, "بسكرة"), (8, "بشار"), (9, "البليدة"), (10, "البويرة"),
    (11, "تمنراست"), (12, "تبسة"), (13, "تلمسان"), (14, "تيارت"), (15, "تيزي وزو"),
    (16, "الجزائر"), (17, "الجلفة"), (18, "جيجل"), (19, "سطيف"), (20, "سعيدة"),
    (21, "سكيكدة"), (22, "سيدي بلعباس"), (23, "عنابة"), (24, "قالمة"), (25, "قسنطينة"),
    (26, "المدية"), (27, "مستغانم"), (28, "المسيلة"), (29, "معسكر"), (30, "ورقلة"),
    (31, "وهران"), (32, "البيض"), (33, "إليزي"), (34, "برج بوعريريج"), (35, "بومرداس"),
    (36, "الطارف"), (37, "تندوف"), (38, "تيسمسيلت"), (39, "الوادي"), (40, "خنشلة"),
    (41, "سوق أهراس"), (42, "تيبازة"), (43, "ميلة"), (44, "عين الدفلى"), (45, "النعامة"),
    (46, "عين تموشنت"), (47, "غرداية"), (48, "غليزان"),
];
