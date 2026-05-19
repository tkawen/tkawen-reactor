//! try.tkawen.com — refined light theme, sophisticated typography.
//! Uses ONLY the official TKAWEN brand v3 palette.

use crate::PageQuery;
use maud::{html, Markup, PreEscaped, DOCTYPE};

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
/* ═════════════ TKAWEN brand v3 · refined light theme ═════════════ */
:root{
  --n0:#fff;--n50:#fafafa;--n100:#f4f4f5;--n200:#e4e4e7;
  --n300:#d4d4d8;--n400:#a1a1aa;--n500:#71717a;--n600:#52525b;
  --n700:#3f3f46;--n800:#27272a;--n900:#18181b;

  --b-ink:#1d4ed8;--b-back-1:#3b82f6;--b-back-2:#1d4ed8;
  --b-front-1:#93c5fd;--b-front-2:#60a5fa;

  --bg:#fafafa;
  --surface:#ffffff;
  --line:#e4e4e7;
  --line-soft:#f4f4f5;
  --text:#18181b;
  --muted:#52525b;
  --dim:#a1a1aa;
}

*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%;text-rendering:optimizeLegibility}
body{
  margin:0;min-height:100vh;color:var(--text);background:var(--bg);
  font-family:'Inter','Cairo',-apple-system,BlinkMacSystemFont,'Segoe UI',system-ui,sans-serif;
  font-feature-settings:"cv11","ss03","cv02","ss01";
  letter-spacing:-.011em;line-height:1.55;
  -webkit-font-smoothing:antialiased;-moz-osx-font-smoothing:grayscale;
  direction:rtl;text-align:right;
}
:lang(en),.lat{font-family:'Inter',sans-serif;direction:ltr;unicode-bidi:embed}
.mono{font-family:'JetBrains Mono','SF Mono',Consolas,monospace}
::selection{background:rgba(29,78,216,.13);color:var(--text)}

.tkw-mark{display:block;width:30px;height:30px;flex-shrink:0}

.topbar{
  padding:24px 32px;display:flex;align-items:center;justify-content:space-between;
  direction:ltr;text-align:left;max-width:1280px;margin:0 auto;
}
.brand-row{display:flex;align-items:center;gap:11px;text-decoration:none}
.brand-wordmark{
  font-family:'Inter',sans-serif;font-weight:800;font-size:18px;
  letter-spacing:-.045em;color:var(--text);
}
.brand-sub{
  color:var(--muted);font-weight:500;font-size:13.5px;
  margin-inline-start:2px;letter-spacing:-.01em;
}
.top-link{
  color:var(--muted);font-size:13.5px;text-decoration:none;font-weight:500;
  display:inline-flex;align-items:center;gap:7px;transition:color .15s;
  letter-spacing:-.01em;
}
.top-link:hover{color:var(--text)}
.top-link-arrow{transition:transform .15s;color:var(--dim)}
.top-link:hover .top-link-arrow{transform:translateX(-3px);color:var(--text)}

.hero{
  max-width:680px;margin:0 auto;padding:64px 24px 40px;text-align:center;direction:rtl;
}
.eyebrow{
  display:inline-flex;align-items:center;gap:8px;padding:5px 12px;
  background:var(--surface);border:1px solid var(--line);color:var(--muted);
  border-radius:999px;font-size:12px;font-weight:500;letter-spacing:-.005em;
  margin-bottom:24px;font-family:'Inter',sans-serif;direction:ltr;
}
.eyebrow .pulse{width:6px;height:6px;border-radius:50%;background:var(--b-back-1)}
h1{
  font-family:'Inter','Cairo',sans-serif;margin:0 0 18px;
  font-size:clamp(34px,5vw,52px);font-weight:700;line-height:1.1;
  letter-spacing:-.038em;color:var(--text);
}
h1 .accent{color:var(--b-back-2);font-weight:700;font-family:'Inter',sans-serif}
.lede{
  color:var(--muted);font-size:17px;max-width:520px;margin:0 auto;
  line-height:1.6;font-weight:400;
}

.products{
  max-width:920px;margin:32px auto 40px;padding:0 24px;
  display:grid;gap:12px;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));
}
.product{
  position:relative;cursor:pointer;text-align:right;
  background:var(--surface);border:1px solid var(--line);border-radius:12px;
  padding:24px 22px;display:flex;flex-direction:column;gap:4px;
  transition:border-color .16s ease,background .15s ease,box-shadow .2s ease;
}
.product:hover{border-color:var(--n300);box-shadow:0 1px 2px rgba(0,0,0,.04)}
.product input[type=radio]{position:absolute;opacity:0;pointer-events:none}
.product:has(input:checked){
  border-color:var(--b-back-2);background:var(--surface);
  box-shadow:0 0 0 1px var(--b-back-2),0 8px 24px -16px rgba(29,78,216,.32);
}
.product-mark{margin-bottom:14px;width:38px;height:38px}
.product-mark svg{width:100%;height:100%}
.product-name{
  font-family:'Inter','Cairo',sans-serif;font-weight:700;font-size:17px;
  letter-spacing:-.018em;color:var(--text);
}
.product-desc{
  color:var(--muted);font-size:13px;line-height:1.6;font-weight:400;margin-top:3px;
}
.product-tag{
  position:absolute;top:18px;left:18px;padding:3px 9px;border-radius:5px;
  font-size:10.5px;font-weight:600;letter-spacing:-.005em;
  background:var(--n100);color:var(--muted);font-family:'Inter',sans-serif;direction:ltr;
}
.product:has(input:checked) .product-tag{background:var(--b-back-2);color:#fff}

.form-wrap{max-width:480px;margin:0 auto;padding:0 24px}
.form-card{
  background:var(--surface);border:1px solid var(--line);border-radius:14px;padding:28px;
}
.form-row{margin-bottom:18px}
.form-row.cols-2{display:grid;grid-template-columns:1fr 1fr;gap:14px}
@media (max-width:520px){.form-row.cols-2{grid-template-columns:1fr}}
label{
  display:block;font-size:12.5px;color:var(--muted);margin-bottom:7px;
  font-weight:500;font-family:'Inter','Cairo',sans-serif;
}
input,select{
  width:100%;padding:11px 14px;font-size:15px;
  background:var(--surface);border:1px solid var(--line);color:var(--text);
  border-radius:8px;outline:none;font-family:inherit;line-height:1.4;
  transition:border-color .12s,box-shadow .12s;letter-spacing:-.01em;
}
input::placeholder{color:var(--dim);font-weight:400}
input:hover,select:hover{border-color:var(--n300)}
input:focus,select:focus{
  border-color:var(--b-back-2);box-shadow:0 0 0 3px rgba(29,78,216,.10);
}
input.lat-input{font-family:'Inter',sans-serif;direction:ltr;text-align:left}
select{
  appearance:none;-webkit-appearance:none;cursor:pointer;
  background-image:linear-gradient(45deg,transparent 50%,var(--muted) 50%),linear-gradient(135deg,var(--muted) 50%,transparent 50%);
  background-position:calc(100% - 18px) 50%,calc(100% - 13px) 50%;
  background-size:5px 5px,5px 5px;background-repeat:no-repeat;padding-inline-end:36px;
}
.trap{position:absolute;left:-9999px;visibility:hidden}

.submit-btn{
  width:100%;margin-top:8px;padding:13px;border:0;border-radius:9px;
  background:var(--b-back-2);color:#fff;
  font-size:14.5px;font-weight:600;cursor:pointer;font-family:inherit;
  letter-spacing:-.012em;transition:background .12s,transform .12s;
}
.submit-btn:hover{background:var(--b-ink)}
.submit-btn:active{transform:translateY(1px)}
.submit-btn span{display:inline-flex;align-items:center;gap:7px}
.submit-btn svg{width:15px;height:15px}

.trust-row{
  margin-top:18px;display:flex;justify-content:center;gap:24px;font-size:12px;
  color:var(--dim);flex-wrap:wrap;font-family:'Inter','Cairo',sans-serif;direction:rtl;
}
.trust-row span{display:inline-flex;align-items:center;gap:6px}
.trust-row span::before{
  content:"";width:4px;height:4px;border-radius:50%;background:var(--b-back-1);
}

.meta-bar{
  max-width:720px;margin:36px auto 0;padding:0 24px;text-align:center;
  font-size:13px;color:var(--muted);font-family:'Inter','Cairo',sans-serif;
}
.meta-bar strong{
  color:var(--text);font-family:'JetBrains Mono',monospace;
  font-weight:600;font-size:13.5px;margin-inline:3px;
}
footer{
  margin-top:72px;padding:24px;text-align:center;color:var(--dim);font-size:12px;
  border-top:1px solid var(--line-soft);font-family:'Inter',sans-serif;direction:ltr;
}
footer a{color:var(--muted);text-decoration:none;transition:color .15s}
footer a:hover{color:var(--text)}

@media (max-width:600px){
  .hero{padding:40px 20px 24px}
  .topbar{padding:18px 20px}
  .form-card{padding:22px 20px}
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
                meta name="color-scheme" content="light";
                meta name="theme-color" content="#fafafa";
                meta name="description" content="ابدأ مع TKAWEN في 30 ثانية — اختر منتجك واحصل على وصول مجاني فوري";
                title { "TKAWEN · ابدأ في 30 ثانية" }
                link rel="canonical" href="https://try.tkawen.com/";
                link rel="icon" type="image/svg+xml" href="https://brand.tkawen.com/parent/tkawen-mark.svg";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&family=Cairo:wght@400;500;600;700;800&family=JetBrains+Mono:wght@400;500;600&display=swap";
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
                    p.lede { "منصة جزائرية متكاملة — اختر ما يهمّك، ونحن نجهّز لكَ حسابك الآن." }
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
                                label for="email" { "البريد الإلكتروني" }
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
                                    (PreEscaped(r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/></svg>"##))
                                }
                            }

                            div.trust-row {
                                span { "بدون بطاقة بنكية" }
                                span { "إلغاء أيّ وقت" }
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

const PRODUCTS: &[(&str, &str, &str, &str, &str)] = &[
    ("mystoq",
     r##"<svg viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" fill="none"><defs><linearGradient id="ms-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient><linearGradient id="ms-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e40af"/></linearGradient><linearGradient id="ms-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#ms-b)"/><rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#ms-m)"/><rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#ms-f)"/></svg>"##,
     "MyStoq",
     "متجر إلكتروني · WhatsApp · Yalidine · Edahabia",
     "90 يوم مجاناً"),
    ("liqaa",
     r##"<svg viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" fill="none"><defs><linearGradient id="lq-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient><linearGradient id="lq-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e40af"/></linearGradient><linearGradient id="lq-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#lq-b)"/><rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#lq-m)"/><rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#lq-f)"/></svg>"##,
     "LIQAA Meet",
     "اجتماعات فيديو · بديل Zoom · مفتوح المصدر",
     "مجاني"),
    ("certify",
     r##"<svg viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" fill="none"><defs><linearGradient id="cr-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient><linearGradient id="cr-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e40af"/></linearGradient><linearGradient id="cr-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#cr-b)"/><rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#cr-m)"/><rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#cr-f)"/></svg>"##,
     "AlgeriaCertify",
     "شهادات تكوينية · تحقّق فوري · بلوكتشين",
     "من 0 دج"),
    ("all",
     r##"<svg viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg" fill="none"><defs><linearGradient id="pa-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient><linearGradient id="pa-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e40af"/></linearGradient><linearGradient id="pa-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#pa-b)"/><rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#pa-m)"/><rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#pa-f)"/></svg>"##,
     "جميع المنتجات",
     "حساب موحَّد · فاتورة واحدة · دخول واحد",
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
