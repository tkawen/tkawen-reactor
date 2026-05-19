//! Tools directory page — lists all 4 tools with brand-consistent cards.

use crate::brand::page;
use axum::response::Html;
use maud::{html, PreEscaped};

struct Tool {
    href: &'static str, name: &'static str, fr: &'static str, desc: &'static str,
    /// SVG icon — uses TKAWEN parent geometry, tinted blue per brand.
    icon: &'static str,
}

const TOOLS: &[Tool] = &[
    Tool {
        href: "/yalidine.php", name: "حاسبة Yalidine", fr: "Calculateur Yalidine",
        desc: "احسب سعر التوصيل لـ 48 ولاية فوريا. أوزان حتى 30 كغ، توصيل منزلي أو Stop-Desk.",
        icon: r##"<svg viewBox="0 0 40 40" class="tkw-mark tkw-mark-lg" xmlns="http://www.w3.org/2000/svg" fill="none"><defs><linearGradient id="ya-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient><linearGradient id="ya-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e40af"/></linearGradient><linearGradient id="ya-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#ya-b)"/><rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#ya-m)"/><rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#ya-f)"/></svg>"##,
    },
    Tool {
        href: "/iban.php", name: "تأكد من IBAN", fr: "Valider IBAN",
        desc: "تحقق فوري من IBAN جزائري (24 محرفاً) أو RIP/CCP بريد الجزائر. يعرض اسم البنك.",
        icon: r##"<svg viewBox="0 0 40 40" class="tkw-mark tkw-mark-lg" xmlns="http://www.w3.org/2000/svg" fill="none"><defs><linearGradient id="ib-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient><linearGradient id="ib-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e40af"/></linearGradient><linearGradient id="ib-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#ib-b)"/><rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#ib-m)"/><rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#ib-f)"/></svg>"##,
    },
    Tool {
        href: "/wilaya.php", name: "البحث عن الولاية", fr: "Wilaya finder",
        desc: "الرمز البريدي → الولاية. ابحث بالرقم أو اسم البلدية. 48 ولاية كاملة.",
        icon: r##"<svg viewBox="0 0 40 40" class="tkw-mark tkw-mark-lg" xmlns="http://www.w3.org/2000/svg" fill="none"><defs><linearGradient id="wi-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient><linearGradient id="wi-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e40af"/></linearGradient><linearGradient id="wi-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#wi-b)"/><rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#wi-m)"/><rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#wi-f)"/></svg>"##,
    },
    Tool {
        href: "/tva.php", name: "حاسبة TVA", fr: "TVA calculator",
        desc: "احسب الضريبة على القيمة المضافة فوريا. 19% أو 9% أو معفى. HT ↔ TTC.",
        icon: r##"<svg viewBox="0 0 40 40" class="tkw-mark tkw-mark-lg" xmlns="http://www.w3.org/2000/svg" fill="none"><defs><linearGradient id="tv-b" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#3b82f6"/><stop offset="100%" stop-color="#0c1a3d"/></linearGradient><linearGradient id="tv-m" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#60a5fa"/><stop offset="100%" stop-color="#1e40af"/></linearGradient><linearGradient id="tv-f" x1="0" y1="0" x2="40" y2="40" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#93c5fd"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><rect x="2" y="20" width="18" height="18" rx="4.5" fill="url(#tv-b)"/><rect x="11" y="11" width="18" height="18" rx="4.5" fill="url(#tv-m)"/><rect x="20" y="2" width="18" height="18" rx="4.5" fill="url(#tv-f)"/></svg>"##,
    },
];

const COMING_SOON: &[(&str, &str)] = &[
    ("محول العملات", "Currency converter"),
    ("حاسبة الأرباح", "Profit calc"),
    ("توليد رمز QR", "QR generator"),
    ("فحص رقم هاتف", "Phone validator"),
    ("مولد فواتير", "Invoice generator"),
    ("حاسبة الزكاة", "Zakat calc"),
];

pub async fn handler() -> Html<String> {
    let body = html! {
        section.hero {
            span.eyebrow {
                span.pulse {}
                span { "أدوات مفتوحة المصدر" }
            }
            h1 { "أدوات مجانية " span.accent { "للتجار الجزائريين" } }
            p.lede { "بنينا هذه الأدوات لأنّنا احتجناها نحن أيضا. مجانية، دقيقة، بالعربية، بدون تسجيل، بدون إعلانات." }
        }

        main.wrap style="max-width:980px" {
            div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:14px" {
                @for t in TOOLS {
                    a href=(t.href) style="background:linear-gradient(180deg,rgba(15,23,42,.72) 0%,rgba(15,23,42,.55) 100%);border:1.5px solid var(--border);border-radius:16px;padding:24px;text-decoration:none;color:inherit;transition:transform .18s,border-color .2s,box-shadow .25s;backdrop-filter:blur(14px);display:flex;flex-direction:column;direction:rtl" onmouseover="this.style.transform='translateY(-3px)';this.style.borderColor='rgba(96,165,250,.32)';this.style.boxShadow='0 18px 40px -16px rgba(59,130,246,.18)'" onmouseout="this.style.transform='';this.style.borderColor='var(--border)';this.style.boxShadow=''" {
                        div style="margin-bottom:14px" { (PreEscaped(t.icon)) }
                        div style="font-family:'Inter','Cairo',sans-serif;font-weight:800;font-size:18px;letter-spacing:-.02em;color:#fff;margin-bottom:3px" { (t.name) }
                        div style="font-size:11px;color:var(--b-front-2);font-style:italic;margin-bottom:10px;direction:ltr" { (t.fr) }
                        div style="font-size:13px;color:var(--muted);line-height:1.7;flex:1" { (t.desc) }
                        div style="margin-top:14px;padding-top:14px;border-top:1px solid var(--border);font-size:13px;color:var(--b-front-2);font-weight:700;direction:rtl" {
                            "افتح الأداة "
                            (PreEscaped(crate::brand::ARROW_LEFT))
                        }
                    }
                }
            }

            div style="margin-top:32px;padding:28px;border:1px dashed var(--border);border-radius:14px;text-align:center" {
                div style="font-size:11px;color:var(--muted);font-weight:700;letter-spacing:.08em;margin-bottom:14px;text-transform:uppercase" { "قريباً · جار التطوير" }
                div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:8px;max-width:720px;margin:0 auto" {
                    @for (ar, fr) in COMING_SOON {
                        div style="padding:11px 14px;background:rgba(2,6,23,.4);border-radius:10px;font-size:13px;color:var(--muted)" {
                            (ar)
                            div style="font-size:10px;color:var(--dim);margin-top:2px;direction:ltr" { (fr) }
                        }
                    }
                }
            }

            (crate::brand::promo_card("index"))
        }
    };

    Html(page(
        "أدوات مجانية للتجار الجزائريين · TKAWEN",
        "مجموعة أدوات مجانية للتجار الجزائريين: حساب Yalidine، تحقق IBAN، البحث عن الولاية، حاسبة TVA. مفتوحة المصدر.",
        "/",
        body,
    ).into_string())
}
