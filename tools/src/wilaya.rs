//! Wilaya finder — postal code or name → wilaya info.

use crate::brand::{page, promo_card};
use axum::{extract::Query, response::Html};
use maud::{html, PreEscaped};
use serde::Deserialize;

#[derive(Deserialize, Default)]
pub struct WilQuery { #[serde(default)] pub q: Option<String> }

struct Wil { id: u8, ar: &'static str, fr: &'static str, zone: char, communes: &'static [&'static str] }

const W: &[Wil] = &[
    Wil{id:1, ar:"أدرار", fr:"Adrar", zone:'C', communes:&["Adrar","Reggane","Aoulef","Timimoun"]},
    Wil{id:2, ar:"الشلف", fr:"Chlef", zone:'B', communes:&["Chlef","Ténès","Oued Sly"]},
    Wil{id:3, ar:"الأغواط", fr:"Laghouat", zone:'B', communes:&["Laghouat","Aflou"]},
    Wil{id:4, ar:"أم البواقي", fr:"Oum El Bouaghi", zone:'B', communes:&["Oum El Bouaghi","Aïn Beïda","Aïn M'lila"]},
    Wil{id:5, ar:"باتنة", fr:"Batna", zone:'B', communes:&["Batna","Barika","Arris"]},
    Wil{id:6, ar:"بجاية", fr:"Béjaïa", zone:'B', communes:&["Béjaïa","Akbou","Kherrata","El Kseur"]},
    Wil{id:7, ar:"بسكرة", fr:"Biskra", zone:'B', communes:&["Biskra","Sidi Okba"]},
    Wil{id:8, ar:"بشار", fr:"Béchar", zone:'C', communes:&["Béchar","Beni Ounif"]},
    Wil{id:9, ar:"البليدة", fr:"Blida", zone:'A', communes:&["Blida","Boufarik","Larbaâ"]},
    Wil{id:10,ar:"البويرة", fr:"Bouira", zone:'B', communes:&["Bouira","Lakhdaria"]},
    Wil{id:11,ar:"تمنراست", fr:"Tamanrasset", zone:'C', communes:&["Tamanrasset","In Salah"]},
    Wil{id:12,ar:"تبسة", fr:"Tébessa", zone:'B', communes:&["Tébessa","Bir el Ater"]},
    Wil{id:13,ar:"تلمسان", fr:"Tlemcen", zone:'B', communes:&["Tlemcen","Maghnia","Remchi"]},
    Wil{id:14,ar:"تيارت", fr:"Tiaret", zone:'B', communes:&["Tiaret","Sougueur"]},
    Wil{id:15,ar:"تيزي وزو", fr:"Tizi Ouzou", zone:'B', communes:&["Tizi Ouzou","Azazga","Draâ Ben Khedda"]},
    Wil{id:16,ar:"الجزائر", fr:"Alger", zone:'A', communes:&["Alger Centre","Bab El Oued","Hussein Dey","Dar El Beïda","Rouïba","Zéralda"]},
    Wil{id:17,ar:"الجلفة", fr:"Djelfa", zone:'B', communes:&["Djelfa","Aïn Oussera","Messaad"]},
    Wil{id:18,ar:"جيجل", fr:"Jijel", zone:'B', communes:&["Jijel","Taher","El Milia"]},
    Wil{id:19,ar:"سطيف", fr:"Sétif", zone:'B', communes:&["Sétif","El Eulma","Aïn Oulmène"]},
    Wil{id:20,ar:"سعيدة", fr:"Saïda", zone:'B', communes:&["Saïda","Aïn El Hadjar"]},
    Wil{id:21,ar:"سكيكدة", fr:"Skikda", zone:'B', communes:&["Skikda","Azzaba","Collo"]},
    Wil{id:22,ar:"سيدي بلعباس", fr:"Sidi Bel Abbès", zone:'B', communes:&["Sidi Bel Abbès","Telagh"]},
    Wil{id:23,ar:"عنابة", fr:"Annaba", zone:'B', communes:&["Annaba","El Bouni","Berrahal"]},
    Wil{id:24,ar:"قالمة", fr:"Guelma", zone:'B', communes:&["Guelma","Hammam Debagh"]},
    Wil{id:25,ar:"قسنطينة", fr:"Constantine", zone:'B', communes:&["Constantine","El Khroub","Hamma Bouziane"]},
    Wil{id:26,ar:"المدية", fr:"Médéa", zone:'B', communes:&["Médéa","Berrouaghia"]},
    Wil{id:27,ar:"مستغانم", fr:"Mostaganem", zone:'B', communes:&["Mostaganem","Hassi Mameche"]},
    Wil{id:28,ar:"المسيلة", fr:"M'Sila", zone:'B', communes:&["M'Sila","Bou Saâda"]},
    Wil{id:29,ar:"معسكر", fr:"Mascara", zone:'B', communes:&["Mascara","Mohammadia"]},
    Wil{id:30,ar:"ورقلة", fr:"Ouargla", zone:'C', communes:&["Ouargla","Touggourt","Hassi Messaoud"]},
    Wil{id:31,ar:"وهران", fr:"Oran", zone:'B', communes:&["Oran","Es Senia","Bir El Djir","Arzew"]},
    Wil{id:32,ar:"البيض", fr:"El Bayadh", zone:'C', communes:&["El Bayadh"]},
    Wil{id:33,ar:"إليزي", fr:"Illizi", zone:'C', communes:&["Illizi","Djanet"]},
    Wil{id:34,ar:"برج بوعريريج", fr:"Bordj Bou Arreridj", zone:'B', communes:&["Bordj Bou Arreridj","Ras El Oued"]},
    Wil{id:35,ar:"بومرداس", fr:"Boumerdes", zone:'A', communes:&["Boumerdes","Boudouaou","Khemis El Khechna","Thénia"]},
    Wil{id:36,ar:"الطارف", fr:"El Tarf", zone:'B', communes:&["El Tarf","El Kala"]},
    Wil{id:37,ar:"تندوف", fr:"Tindouf", zone:'C', communes:&["Tindouf"]},
    Wil{id:38,ar:"تيسمسيلت", fr:"Tissemsilt", zone:'B', communes:&["Tissemsilt"]},
    Wil{id:39,ar:"الوادي", fr:"El Oued", zone:'C', communes:&["El Oued","Guemar"]},
    Wil{id:40,ar:"خنشلة", fr:"Khenchela", zone:'B', communes:&["Khenchela"]},
    Wil{id:41,ar:"سوق أهراس", fr:"Souk Ahras", zone:'B', communes:&["Souk Ahras","Sedrata"]},
    Wil{id:42,ar:"تيبازة", fr:"Tipaza", zone:'A', communes:&["Tipaza","Cherchell","Koléa"]},
    Wil{id:43,ar:"ميلة", fr:"Mila", zone:'B', communes:&["Mila","Ferdjioua"]},
    Wil{id:44,ar:"عين الدفلى", fr:"Aïn Defla", zone:'B', communes:&["Aïn Defla","Khemis Miliana"]},
    Wil{id:45,ar:"النعامة", fr:"Naâma", zone:'C', communes:&["Naâma","Aïn Sefra"]},
    Wil{id:46,ar:"عين تموشنت", fr:"Aïn Témouchent", zone:'B', communes:&["Aïn Témouchent","Beni Saf"]},
    Wil{id:47,ar:"غرداية", fr:"Ghardaïa", zone:'C', communes:&["Ghardaïa","Berriane","Metlili"]},
    Wil{id:48,ar:"غليزان", fr:"Relizane", zone:'B', communes:&["Relizane","Yellel","Oued Rhiou"]},
];

pub async fn handler(Query(q): Query<WilQuery>) -> Html<String> {
    let query = q.q.unwrap_or_default();
    let trimmed = query.trim();

    // Search logic
    let result_match: Option<&Wil> = if trimmed.is_empty() {
        None
    } else if trimmed.chars().all(|c| c.is_ascii_digit()) {
        let prefix: u8 = trimmed.chars().take(2).collect::<String>().parse().unwrap_or(0);
        W.iter().find(|w| w.id == prefix)
    } else {
        let needle_lc = trimmed.to_lowercase();
        W.iter().find(|w|
            w.ar.contains(trimmed) ||
            w.fr.to_lowercase().contains(&needle_lc) ||
            w.communes.iter().any(|c| c.to_lowercase().contains(&needle_lc))
        )
    };

    let body = html! {
        section.hero {
            span.eyebrow {
                span.pulse {}
                span { "48 ولاية · آلاف البلديات" }
            }
            h1 { "أداة البحث عن " span.accent { "الولاية" } }
            p.lede { "أدخل الرمز البريدي (مثلاً 16000) أو اسم الولاية أو البلدية، احصل على كل المعلومات فوراً." }
        }

        main.wrap {
            form method="get" action="/wilaya.php" class="card" {
                label for="q" { "ابحث" }
                input type="text" name="q" id="q" autocomplete="off" value=(trimmed)
                    style="font-size:18px;font-weight:600"
                    placeholder="16000 أو الجزائر أو Alger";
                button type="submit" class="cta" { span { "ابحث" (PreEscaped(crate::brand::ARROW_LEFT)) } }
                div style="margin-top:14px;font-size:12px;color:var(--muted)" {
                    "جرّب: "
                    a href="?q=16000" style="margin-inline:6px" { "16000" }
                    "·"
                    a href="?q=Sétif" style="margin-inline:6px" { "Sétif" }
                    "·"
                    a href="?q=Akbou" style="margin-inline:6px" { "Akbou" }
                }
            }

            @if let Some(w) = result_match {
                section.result {
                    div style="font-family:'JetBrains Mono',monospace;font-size:64px;font-weight:900;color:var(--b-front-1);line-height:1;letter-spacing:-.04em;direction:ltr;text-align:left" { (format!("{:02}", w.id)) }
                    div style="margin-top:14px;font-size:24px;font-weight:800;color:#fff;letter-spacing:-.01em" { "ولاية " (w.ar) }
                    div style="color:var(--muted);font-size:14px;font-style:italic;direction:ltr;text-align:right" { "Wilaya de " (w.fr) }
                    div style="margin-top:10px;display:inline-block;padding:4px 12px;border-radius:999px;background:rgba(96,165,250,.12);color:var(--b-front-2);font-size:11px;font-weight:700;letter-spacing:.04em;font-family:'Inter',sans-serif;direction:ltr" {
                        "Zone " (w.zone) " · "
                        @match w.zone { 'A' => "سريع", 'B' => "عادي", _ => "بعيد" }
                    }

                    div style="margin-top:20px;padding-top:18px;border-top:1px dashed rgba(96,165,250,.18)" {
                        div.result-h { "الرمز البريدي" }
                        div style="font-family:'JetBrains Mono',monospace;font-size:18px;font-weight:700;color:#fff;direction:ltr;text-align:right" {
                            (format!("{:02}000 — {:02}999", w.id, w.id))
                        }
                    }

                    div style="margin-top:18px" {
                        div.result-h { "بلديات رئيسية" }
                        div style="display:flex;flex-wrap:wrap;gap:6px;margin-top:8px" {
                            @for c in w.communes {
                                span style="padding:5px 11px;background:rgba(2,6,23,.5);border:1px solid var(--border);border-radius:6px;font-size:13px;color:var(--text);direction:ltr" { (c) }
                            }
                        }
                    }

                    div style="margin-top:18px;padding-top:14px;border-top:1px dashed rgba(96,165,250,.18)" {
                        a href={ "/yalidine.php?to=" (w.id) } style="color:var(--b-front-2);font-size:13px;text-decoration:none;font-weight:600" {
                            "احسب سعر التوصيل إلى هذه الولاية "
                            (PreEscaped(crate::brand::ARROW_LEFT))
                        }
                    }
                }
            }

            // Browse all wilayas (collapsed in expandable card)
            div.card style="margin-top:18px" {
                div style="font-size:11px;color:var(--muted);font-weight:700;letter-spacing:.08em;text-transform:uppercase;margin-bottom:14px;font-family:'Inter',sans-serif;direction:ltr;text-align:right" { "تصفح كل الولايات" }
                div style="display:grid;grid-template-columns:repeat(auto-fill,minmax(170px,1fr));gap:6px" {
                    @for w in W {
                        a href={ "?q=" (w.ar) } style="padding:9px 12px;background:rgba(2,6,23,.4);border:1px solid var(--border);border-radius:8px;display:flex;align-items:center;gap:8px;font-size:13px;text-decoration:none;color:var(--text);transition:all .15s" onmouseover="this.style.borderColor='rgba(96,165,250,.32)'" onmouseout="this.style.borderColor='var(--border)'" {
                            span style="font-family:'JetBrains Mono',monospace;font-weight:700;color:var(--b-front-2);font-size:11px;min-width:22px;text-align:left" { (format!("{:02}", w.id)) }
                            span { (w.ar) }
                        }
                    }
                }
            }

            (promo_card("wilaya"))
        }
    };

    Html(page(
        if let Some(w) = result_match {
            format!("ولاية {} ({}) · {} · TKAWEN", w.ar, w.id, w.fr)
        } else { "أداة البحث عن الولاية الجزائرية · TKAWEN".to_string() }.as_str(),
        "اعرف ولايتك من الرمز البريدي. 48 ولاية، آلاف البلديات. ابحث بالرمز أو اسم البلدية أو الولاية.",
        "/wilaya.php",
        body,
    ).into_string())
}
