//! Maud template for try.tkawen.com — matches tkawen.com dark/spectrum design.

use crate::PageQuery;
use maud::{html, Markup, PreEscaped, DOCTYPE};

const CSS: &str = r##"
:root{
  --bg:#020617;--bg-2:#0f172a;--card:rgba(15,23,42,.72);
  --border:rgba(148,163,184,.14);--border-hi:rgba(6,182,212,.4);
  --text:#f8fafc;--muted:#94a3b8;--dim:#475569;
  --cyan:#06b6d4;--green:#10b981;--amber:#f59e0b;--purple:#a855f7;--rose:#f43f5e;
}
*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%}
body{margin:0;min-height:100vh;color:var(--text);
  font-family:'Inter',-apple-system,BlinkMacSystemFont,'Cairo','Segoe UI',system-ui,sans-serif;
  font-feature-settings:"cv11","ss03","cv02";letter-spacing:-.01em;line-height:1.5;
  background:
    radial-gradient(ellipse 80% 50% at 15% -20%,rgba(6,182,212,.13),transparent 60%),
    radial-gradient(ellipse 60% 40% at 90% 110%,rgba(168,85,247,.10),transparent 60%),
    radial-gradient(ellipse 50% 30% at 50% 50%,rgba(16,185,129,.06),transparent 70%),
    var(--bg);
  -webkit-font-smoothing:antialiased;-moz-osx-font-smoothing:grayscale;
  direction:rtl;text-align:right;
}
:lang(en),.lat{font-family:'Inter',sans-serif;direction:ltr;unicode-bidi:embed}
.mono{font-family:'JetBrains Mono','SF Mono',Consolas,monospace}
::selection{background:rgba(6,182,212,.35);color:#fff}

/* Top brand bar */
.topbar{padding:20px 28px;display:flex;align-items:center;justify-content:space-between;direction:ltr;text-align:left}
.brand{display:flex;align-items:center;gap:10px;font-weight:900;font-size:18px;letter-spacing:-.03em;color:#fff;text-decoration:none}
.brand-dot{width:8px;height:8px;border-radius:50%;background:var(--green);box-shadow:0 0 14px var(--green);animation:pulse 2.4s infinite}
@keyframes pulse{0%,100%{opacity:1}50%{opacity:.45}}
.brand-by{color:var(--muted);font-weight:500;font-size:13px;margin-inline-start:6px}
.top-link{color:var(--muted);font-size:13px;text-decoration:none;transition:color .15s}
.top-link:hover{color:#fff}

/* Hero */
.hero{max-width:720px;margin:0 auto;padding:36px 24px 16px;text-align:center}
.eyebrow{display:inline-flex;align-items:center;gap:8px;padding:6px 14px;
  background:rgba(6,182,212,.10);border:1px solid rgba(6,182,212,.22);color:var(--cyan);
  border-radius:999px;font-size:11px;font-weight:700;letter-spacing:.10em;margin-bottom:18px;text-transform:uppercase}
.eyebrow .dotc{width:6px;height:6px;border-radius:50%;background:var(--cyan);box-shadow:0 0 8px var(--cyan)}
h1{font-family:'Inter','Cairo',sans-serif;margin:0 0 14px;font-size:42px;font-weight:900;line-height:1.15;letter-spacing:-.035em;
  background:linear-gradient(135deg,#fff 0%,#cbd5e1 70%,#94a3b8 100%);
  -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
h1 .accent{background:linear-gradient(135deg,var(--cyan),var(--purple));
  -webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}
.lede{color:var(--muted);font-size:16px;max-width:520px;margin:0 auto;line-height:1.65}

/* Product picker */
.products{max-width:980px;margin:32px auto 24px;padding:0 20px;
  display:grid;gap:14px;grid-template-columns:repeat(auto-fit,minmax(220px,1fr))}
.product{position:relative;cursor:pointer;text-align:right;overflow:hidden;
  background:var(--card);border:1.5px solid var(--border);border-radius:14px;
  padding:22px 20px;transition:transform .15s ease,border-color .2s ease,background .2s ease;
  backdrop-filter:blur(12px);-webkit-backdrop-filter:blur(12px)}
.product:hover{transform:translateY(-2px);border-color:var(--border-hi)}
.product input[type=radio]{position:absolute;opacity:0;pointer-events:none}
.product:has(input:checked){border-color:var(--cyan);
  background:linear-gradient(135deg,rgba(6,182,212,.14),var(--card));
  box-shadow:0 0 0 4px rgba(6,182,212,.08),0 8px 24px -8px rgba(6,182,212,.25)}
.product-icon{width:42px;height:42px;border-radius:12px;display:grid;place-items:center;
  background:rgba(6,182,212,.10);color:var(--cyan);margin-bottom:14px;font-size:20px}
.product:has(input:checked) .product-icon{background:var(--cyan);color:#fff}
.product-name{font-weight:800;font-size:17px;margin-bottom:5px;letter-spacing:-.01em}
.product-desc{color:var(--muted);font-size:12.5px;line-height:1.55}
.product-tag{position:absolute;top:14px;left:14px;padding:3px 9px;border-radius:5px;
  font-size:10px;font-weight:800;letter-spacing:.04em;
  background:rgba(16,185,129,.15);color:var(--green)}
.product:has(input:checked) .product-tag{background:var(--green);color:#fff}

/* Form */
.form-wrap{max-width:500px;margin:0 auto;padding:0 20px}
.form-card{background:var(--card);border:1px solid var(--border);border-radius:16px;
  padding:26px;backdrop-filter:blur(12px)}
.form-row{margin-bottom:14px}
.form-row.cols-2{display:grid;grid-template-columns:1fr 1fr;gap:12px}
@media (max-width:520px){.form-row.cols-2{grid-template-columns:1fr}}
label{display:block;font-size:11px;color:var(--muted);margin-bottom:6px;font-weight:600;letter-spacing:.04em;text-transform:uppercase}
input,select{width:100%;padding:12px 14px;font-size:15px;
  background:rgba(2,6,23,.7);border:1px solid var(--border);color:var(--text);
  border-radius:9px;outline:none;font-family:inherit;transition:border-color .12s,background .15s}
input:focus,select:focus{border-color:var(--cyan);background:rgba(2,6,23,.9)}
input.lat-input{font-family:'JetBrains Mono',monospace;direction:ltr;text-align:left;letter-spacing:.02em}
select{appearance:none;-webkit-appearance:none;
  background-image:linear-gradient(45deg,transparent 50%,var(--muted) 50%),linear-gradient(135deg,var(--muted) 50%,transparent 50%);
  background-position:calc(100% - 18px) 50%,calc(100% - 13px) 50%;background-size:5px 5px,5px 5px;background-repeat:no-repeat;padding-inline-end:36px}
.trap{position:absolute;left:-9999px;visibility:hidden}

.submit-btn{width:100%;margin-top:8px;padding:15px;border:0;border-radius:10px;
  background:linear-gradient(135deg,var(--cyan),#0891b2);color:#fff;
  font-size:15px;font-weight:800;cursor:pointer;font-family:inherit;letter-spacing:-.01em;
  transition:transform .12s,box-shadow .15s;position:relative;overflow:hidden}
.submit-btn::before{content:"";position:absolute;inset:0;
  background:linear-gradient(135deg,var(--purple),var(--cyan));opacity:0;transition:opacity .25s}
.submit-btn:hover::before{opacity:1}
.submit-btn:hover{transform:translateY(-1px);box-shadow:0 14px 30px -10px rgba(6,182,212,.45)}
.submit-btn span{position:relative;z-index:1}

.trust-row{margin-top:16px;display:flex;justify-content:center;gap:18px;font-size:11px;color:var(--dim);flex-wrap:wrap}
.trust-row span{display:inline-flex;align-items:center;gap:5px}
.trust-row span::before{content:"";width:5px;height:5px;border-radius:50%;background:var(--green);box-shadow:0 0 6px var(--green)}

.meta-bar{max-width:720px;margin:36px auto 0;padding:0 20px;text-align:center;font-size:12px;color:var(--dim)}
.meta-bar strong{color:var(--text);font-family:'JetBrains Mono',monospace}

.render-badge{position:fixed;bottom:14px;left:14px;padding:6px 10px;border-radius:6px;
  background:rgba(0,0,0,.4);border:1px solid var(--border);color:var(--muted);
  font-size:10px;font-family:'JetBrains Mono',monospace;direction:ltr;
  backdrop-filter:blur(8px);user-select:none}

@media (max-width:600px){
  h1{font-size:30px}
  .hero{padding:24px 16px 8px}
  .topbar{padding:14px 18px}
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
                meta name="theme-color" content="#020617";
                meta name="description" content="ابدأ مع TKAWEN في 30 ثانية — اختر منتجك واحصل على وصول مجاني فوري";
                title { "TKAWEN · ابدأ في 30 ثانية" }
                link rel="canonical" href="https://try.tkawen.com/";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800;900&family=Cairo:wght@400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;700&display=swap";
                meta property="og:title" content="TKAWEN · ابدأ في 30 ثانية";
                meta property="og:description" content="اختر منتجك واحصل على وصول مجاني فوري";
                meta property="og:type" content="website";
                meta property="og:url" content="https://try.tkawen.com/";
                meta property="og:locale" content="ar_DZ";
                style { (PreEscaped(CSS)) }
            }
            body {
                header.topbar {
                    a.brand href="https://tkawen.com" {
                        span.brand-dot {}
                        span class="lat" { "TKAWEN" }
                        span.brand-by { "· try" }
                    }
                    a.top-link href="https://tkawen.com" { "→ tkawen.com" }
                }

                section.hero {
                    span.eyebrow {
                        span.dotc {}
                        "ابدأ في 30 ثانية"
                    }
                    h1 { "اختر منتجك من " span.accent { "TKAWEN" } }
                    p.lede { "منصة جزائرية متكاملة — اختر ما يهمك، ونحن نجهز لك حسابك الآن." }
                }

                form method="post" action="/" id="signup" {
                    div.products role="radiogroup" aria-label="اختر منتجك" {
                        @for (slug, icon, name, desc, tag) in PRODUCTS {
                            label.product {
                                input type="radio" name="product" value=(slug) checked[*slug == pre_product];
                                span.product-tag { (tag) }
                                div.product-icon { (PreEscaped(icon)) }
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
                                    class="lat-input"
                                    autocomplete="email"
                                    value=(pre_email)
                                    placeholder="you@example.com";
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
                                span { "افتح حسابي مجاناً  ←" }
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

                script {
                    (PreEscaped(r#"
                    // Product card click → check the radio
                    document.querySelectorAll('.product').forEach(p => {
                      p.addEventListener('click', e => {
                        if (e.target.tagName !== 'INPUT') {
                          const r = p.querySelector('input[type=radio]');
                          if (r) { r.checked = true; r.dispatchEvent(new Event('change', {bubbles:true})); }
                        }
                      });
                    });
                    // Fire pageview to capture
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

// ─── Product catalogue ────────────────────────────────────────
const PRODUCTS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "mystoq",
        r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4z"/><line x1="3" y1="6" x2="21" y2="6"/><path d="M16 10a4 4 0 0 1-8 0"/></svg>"##,
        "MyStoq",
        "متجر إلكتروني · WhatsApp · Yalidine · Edahabia",
        "90 يوم مجاناً",
    ),
    (
        "liqaa",
        r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m22 8-6 4 6 4V8Z"/><rect width="14" height="12" x="2" y="6" rx="2" ry="2"/></svg>"##,
        "LIQAA Meet",
        "اجتماعات فيديو · بديل Zoom · مفتوح المصدر",
        "مجاني",
    ),
    (
        "certify",
        r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8" r="6"/><path d="M15.477 12.89 17 22l-5-3-5 3 1.523-9.11"/></svg>"##,
        "AlgeriaCertify",
        "شهادات تكوينية · تحقق فوري · بلوكتشين",
        "من 0 دج",
    ),
    (
        "all",
        r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09Z"/><path d="m12 15-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2Z"/><path d="M9 12H4s.55-3.03 2-4c1.62-1.08 5 0 5 0"/><path d="M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5"/></svg>"##,
        "جميع المنتجات",
        "حساب موحد · فاتورة واحدة · دخول واحد",
        "الكل",
    ),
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
