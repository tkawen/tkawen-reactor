//! TVA (VAT) calculator — DZ rates 19%/9%/0%, HT↔TTC bi-directional.

use crate::brand::{page, promo_card};
use axum::{extract::Query, response::Html};
use maud::{html, PreEscaped};
use serde::Deserialize;

#[derive(Deserialize, Default)]
pub struct TvaQuery {
    #[serde(default)] pub amount: Option<f64>,
    #[serde(default)] pub rate: Option<u8>,
    #[serde(default)] pub direction: Option<String>,
}

fn fmt_dzd(n: f64) -> String {
    let int = n.trunc() as i64;
    let frac = ((n.fract() * 100.0).abs().round()) as u32;
    let int_str = {
        let s = int.abs().to_string();
        let mut out = String::with_capacity(s.len() + 3);
        for (i, c) in s.chars().rev().enumerate() {
            if i > 0 && i % 3 == 0 { out.push(','); }
            out.push(c);
        }
        out.chars().rev().collect::<String>()
    };
    if int < 0 { format!("-{}.{:02}", int_str, frac) }
    else { format!("{}.{:02}", int_str, frac) }
}

pub async fn handler(Query(q): Query<TvaQuery>) -> Html<String> {
    let amount = q.amount.unwrap_or(0.0).clamp(0.0, 999_999_999.0);
    let rate = match q.rate.unwrap_or(19) { 0 => 0, 9 => 9, _ => 19 };
    let dir = q.direction.as_deref().unwrap_or("ht-to-ttc");
    let dir_ht = dir != "ttc-to-ht";

    let result = if amount > 0.0 {
        let r = rate as f64 / 100.0;
        let (ht, ttc, vat) = if dir_ht {
            let ht = amount;
            let ttc = ht * (1.0 + r);
            (ht, ttc, ttc - ht)
        } else {
            let ttc = amount;
            let ht = ttc / (1.0 + r);
            (ht, ttc, ttc - ht)
        };
        Some((ht, ttc, vat))
    } else { None };

    let body = html! {
        section.hero {
            span.eyebrow {
                span.pulse {}
                span { "أداة مجانية · للسوق الجزائري" }
            }
            h1 { "حاسبة " span.accent { "TVA" } " الجزائرية" }
            p.lede { "احسب الضريبة على القيمة المضافة فوريا. 19% أو 9% أو معفى. تحويل من HT إلى TTC وبالعكس." }
        }

        main.wrap {
            form method="get" action="/tva.php" class="card" {
                div.toggle {
                    label {
                        input type="radio" name="direction" value="ht-to-ttc" checked[dir_ht];
                        span { "HT → TTC (إضافة TVA)" }
                    }
                    label {
                        input type="radio" name="direction" value="ttc-to-ht" checked[!dir_ht];
                        span { "TTC → HT (استخراج TVA)" }
                    }
                }

                div style="margin-top:16px" {
                    label for="amount" { "المبلغ (دج)" }
                    input type="number" id="amount" name="amount" min="0" step="0.01" inputmode="decimal"
                        class="lat-input" value=(if amount > 0.0 { format!("{}", amount) } else { String::new() })
                        style="font-size:22px;font-weight:700"
                        placeholder="0.00";
                }

                div style="margin-top:16px" {
                    label { "معدل TVA" }
                    div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:8px" {
                        @for r in [19u8, 9, 0] {
                            label style="margin:0;cursor:pointer;text-align:center;padding:14px 10px;border:2px solid var(--border);border-radius:10px;transition:all .15s" class=(if rate == r { "rate-on" } else { "" }) {
                                input type="radio" name="rate" value=(r) checked[rate == r] style="position:absolute;opacity:0";
                                div style="font-family:'JetBrains Mono',monospace;font-size:24px;font-weight:900;color:#fff;line-height:1" { (r) "٪" }
                                div style="font-size:11px;color:var(--muted);margin-top:5px;font-weight:600" {
                                    @match r {
                                        19 => "المعدل الأساسي",
                                        9 => "معدل مخفض",
                                        _ => "معفى من TVA",
                                    }
                                }
                            }
                        }
                    }
                    style { (PreEscaped("label:has(input:checked){border-color:var(--b-back-1)!important;background:rgba(59,130,246,.08)}label:has(input:checked) div:first-of-type{color:var(--b-front-1)!important}")) }
                }

                button type="submit" class="cta" { span { "احسب" (PreEscaped(crate::brand::ARROW_LEFT)) } }
            }

            @if let Some((ht, ttc, vat)) = result {
                section.result {
                    div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:10px;margin-bottom:14px" {
                        div style="text-align:center;padding:14px 10px;background:rgba(2,6,23,.4);border-radius:10px" {
                            div.result-h { "HT" }
                            div style="font-family:'JetBrains Mono',monospace;font-weight:900;font-size:22px;color:#fff;line-height:1" { (fmt_dzd(ht)) }
                            div style="font-size:11px;color:var(--muted);margin-top:4px" { "دج · قبل TVA" }
                        }
                        div style="text-align:center;padding:14px 10px;background:rgba(59,130,246,.1);border:1px solid rgba(96,165,250,.2);border-radius:10px" {
                            div.result-h { "TVA " (rate) "٪" }
                            div style="font-family:'JetBrains Mono',monospace;font-weight:900;font-size:22px;color:var(--b-front-1);line-height:1" { (fmt_dzd(vat)) }
                            div style="font-size:11px;color:var(--muted);margin-top:4px" { "دج · الضريبة" }
                        }
                        div style="text-align:center;padding:14px 10px;background:rgba(2,6,23,.4);border-radius:10px" {
                            div.result-h { "TTC" }
                            div style="font-family:'JetBrains Mono',monospace;font-weight:900;font-size:22px;color:#fff;line-height:1" { (fmt_dzd(ttc)) }
                            div style="font-size:11px;color:var(--muted);margin-top:4px" { "دج · شاملاً" }
                        }
                    }
                    div style="padding:14px;background:rgba(2,6,23,.4);border-radius:10px;font-size:13px;color:var(--muted);text-align:center" {
                        @if dir_ht {
                            "إذا فاتورتك "
                            span style="font-family:'JetBrains Mono',monospace;color:#fff;font-weight:700" { (fmt_dzd(ht)) }
                            " دج قبل الضريبة، يدفع الزبون "
                            span style="font-family:'JetBrains Mono',monospace;color:var(--b-front-1);font-weight:700" { (fmt_dzd(ttc)) }
                            " دج"
                        } @else {
                            "إذا الزبون يدفع "
                            span style="font-family:'JetBrains Mono',monospace;color:#fff;font-weight:700" { (fmt_dzd(ttc)) }
                            " دج، فأنت تحتفظ بـ "
                            span style="font-family:'JetBrains Mono',monospace;color:var(--b-front-1);font-weight:700" { (fmt_dzd(ht)) }
                            " دج"
                        }
                    }
                }
            }

            (promo_card("tva"))
        }
    };

    Html(page(
        "حاسبة TVA الجزائرية · 19% / 9% / 0%",
        "احسب TVA (الضريبة على القيمة المضافة) في الجزائر فوريا. 19% أو 9% أو معفى. تحويل HT ↔ TTC بضغطة واحدة.",
        "/tva.php",
        body,
    ).into_string())
}
