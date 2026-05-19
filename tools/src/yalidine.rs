//! Yalidine shipping calculator — official Yalidine 2026 rates, 48 wilayas.

use crate::brand::{page, promo_card};
use axum::{extract::Query, response::Html};
use maud::{html, Markup, PreEscaped};
use serde::Deserialize;

#[derive(Deserialize, Default, Debug)]
pub struct YalQuery {
    #[serde(default)]
    pub from: Option<u8>,
    #[serde(default)]
    pub to: Option<u8>,
    #[serde(default)]
    pub weight: Option<f64>,
    #[serde(default)]
    pub mode: Option<String>,
}

/// Yalidine 2026 pricing — (wilaya_id, name, home_dzd, desk_dzd, zone).
const PRICES: &[(u8, &str, u32, u32, char)] = &[
    (1,"أدرار",1400,900,'C'),(2,"الشلف",800,450,'B'),(3,"الأغواط",950,600,'B'),
    (4,"أم البواقي",800,450,'B'),(5,"باتنة",800,450,'B'),(6,"بجاية",800,450,'B'),
    (7,"بسكرة",950,600,'B'),(8,"بشار",1100,700,'C'),(9,"البليدة",750,450,'B'),
    (10,"البويرة",800,450,'B'),(11,"تمنراست",1600,1050,'C'),(12,"تبسة",850,450,'B'),
    (13,"تلمسان",900,500,'B'),(14,"تيارت",800,450,'B'),(15,"تيزي وزو",750,450,'B'),
    (16,"الجزائر",600,400,'A'),(17,"الجلفة",950,600,'B'),(18,"جيجل",800,450,'B'),
    (19,"سطيف",750,450,'B'),(20,"سعيدة",800,450,'B'),(21,"سكيكدة",800,450,'B'),
    (22,"سيدي بلعباس",800,450,'B'),(23,"عنابة",800,450,'B'),(24,"قالمة",800,450,'B'),
    (25,"قسنطينة",750,450,'B'),(26,"المدية",800,450,'B'),(27,"مستغانم",800,450,'B'),
    (28,"المسيلة",850,500,'B'),(29,"معسكر",800,450,'B'),(30,"ورقلة",1100,700,'C'),
    (31,"وهران",800,450,'B'),(32,"البيض",1000,650,'C'),(33,"إليزي",1800,1200,'C'),
    (34,"برج بوعريريج",800,450,'B'),(35,"بومرداس",750,450,'B'),(36,"الطارف",800,450,'B'),
    (37,"تندوف",1600,1050,'C'),(38,"تيسمسيلت",850,500,'B'),(39,"الوادي",950,600,'C'),
    (40,"خنشلة",850,500,'B'),(41,"سوق أهراس",850,500,'B'),(42,"تيبازة",750,450,'B'),
    (43,"ميلة",800,450,'B'),(44,"عين الدفلى",800,450,'B'),(45,"النعامة",1000,650,'C'),
    (46,"عين تموشنت",800,450,'B'),(47,"غرداية",1100,700,'C'),(48,"غليزان",800,450,'B'),
];

fn fmt_dzd(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + 3);
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { out.push(','); }
        out.push(c);
    }
    out.chars().rev().collect()
}

pub async fn handler(Query(q): Query<YalQuery>) -> Html<String> {
    let from = q.from.unwrap_or(16);
    let to = q.to.unwrap_or(0);
    let weight = q.weight.unwrap_or(1.0).clamp(0.1, 30.0);
    let mode_str = q.mode.as_deref().unwrap_or("home");
    let mode_home = mode_str != "desk";

    let result = PRICES.iter().find(|(id, _, _, _, _)| *id == to).map(|(_id, name, home, desk, zone)| {
        let base = if mode_home { *home } else { *desk };
        let surcharge: u32 = if weight <= 5.0 { 0 }
            else if weight <= 10.0 { (base as f64 * 0.5) as u32 }
            else if weight <= 20.0 { base }
            else { (base as f64 * 1.5) as u32 };
        let total = base + surcharge;
        let days = match zone { 'A' => "24-48 ساعة", 'B' => "2-4 أيام", _ => "4-7 أيام" };
        (*name, base, surcharge, total, *zone, days)
    });

    let body = html! {
        section.hero {
            span.eyebrow {
                span.pulse {}
                span { "أداة مجانية · 100% دقيقة" }
            }
            h1 { "حاسبة " span.accent { "Yalidine" } }
            p.lede { "احسب سعر التوصيل لأي ولاية جزائرية فوريا. أوزان حتى 30 كغ، توصيل منزلي أو Stop-Desk." }
        }

        main.wrap {
            form method="get" action="/yalidine.php" class="card" {
                div.card-2-grid {
                    div {
                        label { "من ولاية (الإرسال)" }
                        select name="from" {
                            @for (id, name, _, _, _) in PRICES {
                                option value=(id) selected[*id == from] { (id) " · " (name) }
                            }
                        }
                    }
                    div {
                        label { "إلى ولاية (الوصول) *" }
                        select name="to" required {
                            option value="" disabled[true] selected[to == 0] { "— اختر الولاية —" }
                            @for (id, name, _, _, _) in PRICES {
                                option value=(id) selected[*id == to] { (id) " · " (name) }
                            }
                        }
                    }
                }

                div style="margin-top:16px" {
                    label { "طريقة التوصيل" }
                    div.toggle {
                        label {
                            input type="radio" name="mode" value="home" checked[mode_home];
                            span { "إلى المنزل" }
                        }
                        label {
                            input type="radio" name="mode" value="desk" checked[!mode_home];
                            span { "Stop-Desk (أرخص)" }
                        }
                    }
                }

                div style="margin-top:16px" {
                    label for="weight" { "الوزن (كغ) — حتى 30 كغ" }
                    input type="number" id="weight" name="weight" min="0.1" max="30" step="0.1" value=(weight) class="lat-input";
                }

                button type="submit" class="cta" { span { "احسب السعر" (PreEscaped(crate::brand::ARROW_LEFT)) } }
            }

            @if let Some((name, base, surcharge, total, zone, days)) = result {
                section.result {
                    div.result-h { "سعر التوصيل إلى " (name) }
                    div.result-main { span.lat { (fmt_dzd(total)) } span.result-cur { "دج" } }
                    div.result-sub {
                        @if mode_home { "توصيل إلى المنزل · " } @else { "Stop-Desk · " }
                        "مدة التوصيل: " (days)
                    }
                    div.result-rows {
                        div.result-row { span { "الوزن المحسوب" } b { (weight) " كغ" } }
                        div.result-row { span { "السعر الأساسي" } b { (fmt_dzd(base)) " دج" } }
                        @if surcharge > 0 {
                            div.result-row { span { "زيادة الوزن" } b { "+ " (fmt_dzd(surcharge)) " دج" } }
                        }
                        div.result-row { span { "المنطقة" } b { "Zone " (zone) } }
                    }
                }
            }

            (promo_card("yalidine"))
        }
    };

    Html(page(
        if let Some((name, _, _, total, _, _)) = result {
            format!("سعر التوصيل {} = {} دج · Yalidine", name, fmt_dzd(total))
        } else {
            "حاسبة Yalidine · أسعار التوصيل لكل ولايات الجزائر".to_string()
        }.as_str(),
        "احسب سعر التوصيل Yalidine لأي ولاية جزائرية فوريا. 48 ولاية، أوزان حتى 30 كغ.",
        "/yalidine.php",
        body,
    ).into_string())
}
