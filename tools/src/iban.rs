//! IBAN / RIP validator — ISO 13616 mod-97 + DZ bank registry.

use crate::brand::{page, promo_card};
use axum::{extract::Query, response::Html};
use maud::{html, PreEscaped};
use serde::Deserialize;

#[derive(Deserialize, Default)]
pub struct IbanQuery { #[serde(default)] pub iban: Option<String> }

struct Validation {
    valid: bool, kind: &'static str, error: String,
    bank: String, bank_name: String, branch: String, account: String, key: String,
    normalized: String,
}

fn bank_name(code: &str) -> &'static str {
    match code {
        "001" => "البنك المركزي الجزائري",
        "002" => "بنك التنمية المحلية (BDL)",
        "003" => "بنك الجزائر الخارجي (BEA)",
        "004" => "البنك الوطني الجزائري (BNA)",
        "005" => "القرض الشعبي الجزائري (CPA)",
        "006" => "الصندوق الوطني للتوفير والاحتياط (CNEP)",
        "007" => "بريد الجزائر (Algérie Poste / CCP)",
        "008" => "البنك الفلاحي والتنمية الريفية (BADR)",
        "011" => "AGB — Gulf Bank Algeria",
        "012" => "BNP Paribas El Djazaïr",
        "014" => "Société Générale Algérie",
        "020" => "Salam Bank Algérie",
        "023" => "بنك البركة الجزائري",
        _ => "بنك غير معروف",
    }
}

/// Big-integer mod 97 using piecewise reduction.
fn mod97_string(numeric: &str) -> u32 {
    let mut rem: u64 = 0;
    for c in numeric.chars() {
        let d = c.to_digit(10).unwrap_or(0) as u64;
        rem = (rem * 10 + d) % 97;
    }
    rem as u32
}

fn validate(input: &str) -> Validation {
    let normalized: String = input.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    let mut v = Validation {
        valid: false, kind: "unknown", error: String::new(),
        bank: String::new(), bank_name: String::new(), branch: String::new(),
        account: String::new(), key: String::new(), normalized: normalized.clone(),
    };

    if !normalized.chars().all(|c| c.is_ascii_alphanumeric()) {
        v.error = "يحتوي على رموز غير صالحة".into();
        return v;
    }

    // DZ IBAN: 24 chars, starts with DZ
    if normalized.len() == 24 && normalized.starts_with("DZ") {
        v.kind = "iban";
        let rearranged = format!("{}{}", &normalized[4..], &normalized[..4]);
        let mut numeric = String::with_capacity(64);
        for c in rearranged.chars() {
            if c.is_ascii_alphabetic() {
                numeric.push_str(&((c as u32) - ('A' as u32) + 10).to_string());
            } else {
                numeric.push(c);
            }
        }
        v.valid = mod97_string(&numeric) == 1;
        if !v.valid { v.error = "فشل التحقق — رقم IBAN غير صحيح".into(); }
        v.bank = normalized[4..7].to_string();
        v.branch = normalized[7..12].to_string();
        v.account = normalized[12..22].to_string();
        v.key = normalized[22..24].to_string();
        v.bank_name = bank_name(&v.bank).to_string();
        return v;
    }

    // DZ RIP: 20 digits
    if normalized.len() == 20 && normalized.chars().all(|c| c.is_ascii_digit()) {
        v.kind = "rip";
        v.bank = normalized[0..3].to_string();
        v.branch = normalized[3..8].to_string();
        v.account = normalized[8..18].to_string();
        v.key = normalized[18..20].to_string();
        v.bank_name = bank_name(&v.bank).to_string();

        // RIB key check: key = (97 - ((bank+branch+account) * 100 mod 97)) mod 97
        let payload = format!("{}{}{}", v.bank, v.branch, v.account);
        let rem = mod97_string(&payload);
        let expected_num = (97 - (rem * 100) % 97) % 97;
        let expected = if expected_num == 0 { "97".to_string() } else { format!("{:02}", expected_num) };
        v.valid = v.key == expected;
        if !v.valid {
            v.error = format!("مفتاح RIB غير صحيح — المتوقع: {}، الموجود: {}", expected, v.key);
        }
        return v;
    }

    v.error = format!("طول غير معروف: {} محرفا. IBAN جزائري: 24 محرفا يبدأ بـ DZ. RIP: 20 رقماً.", normalized.len());
    v
}

pub async fn handler(Query(q): Query<IbanQuery>) -> Html<String> {
    let input = q.iban.unwrap_or_default();
    let result = if !input.trim().is_empty() { Some(validate(&input)) } else { None };

    let body = html! {
        section.hero {
            span.eyebrow {
                span.pulse {}
                span { "أداة مجانية · مفتوحة المصدر" }
            }
            h1 { "تأكد من " span.accent { "IBAN" } " أو RIP" }
            p.lede { "يقبل IBAN كامل (24 محرفاً يبدأ بـ DZ) أو RIP/CCP بريد الجزائر (20 رقماً). يعرض اسم البنك ويتحقق من المفتاح." }
        }

        main.wrap {
            form method="get" action="/iban.php" class="card" {
                label for="iban" { "أدخل IBAN أو RIP" }
                input type="text" name="iban" id="iban" autocomplete="off" spellcheck="false" class="lat-input"
                    value=(input)
                    style="font-size:18px;letter-spacing:.05em;padding:14px 16px"
                    placeholder="DZ00 0000 0000 0000 0000 00";
                button type="submit" class="cta" { span { "تحقق" (PreEscaped(crate::brand::ARROW_LEFT)) } }
                div style="margin-top:14px;font-size:12px;color:var(--muted);direction:ltr;text-align:right" {
                    "جرّب: "
                    a href="?iban=DZ3800200100400123456789" style="font-family:'JetBrains Mono',monospace;background:rgba(255,255,255,.04);padding:2px 6px;border-radius:4px" { "DZ3800200100400123456789" }
                }
            }

            @if let Some(r) = result {
                @if r.valid {
                    section.result {
                        div.result-h { "✓ صالح · " (if r.kind == "iban" { "IBAN جزائري (24 محرفاً)" } else { "RIP / حساب جزائر بوست (20 رقماً)" }) }
                        div style="font-size:22px;font-weight:800;color:#fff;margin-bottom:16px;letter-spacing:-.01em" { (r.bank_name) }
                        div.result-rows {
                            div.result-row { span { "رمز البنك" } b { (r.bank) } }
                            div.result-row { span { "رمز الفرع" } b { (r.branch) } }
                            div.result-row { span { "رقم الحساب" } b { (r.account) } }
                            div.result-row { span { "مفتاح RIB" } b { (r.key) } }
                            div.result-row { span { "الكامل" } b { (r.normalized) } }
                        }
                    }
                } @else {
                    section.result style="background:linear-gradient(135deg,rgba(239,68,68,.08),rgba(15,23,42,.65));border-color:rgba(239,68,68,.32)" {
                        div.result-h style="color:#fca5a5" { "✗ غير صالح" }
                        div style="font-size:16px;font-weight:700;color:#fecaca" { (r.error) }
                        div style="margin-top:10px;font-family:'JetBrains Mono',monospace;color:var(--muted);font-size:13px;direction:ltr;text-align:right" { (r.normalized) }
                    }
                }
            }

            (promo_card("iban"))
        }
    };

    Html(page(
        "تحقق من IBAN جزائري · أداة TKAWEN",
        "تأكد من صحة رقم IBAN جزائري (24 محرفاً) أو RIP/CCP بريد الجزائر. فوريا، مجانا، يعرض اسم البنك.",
        "/iban.php",
        body,
    ).into_string())
}
