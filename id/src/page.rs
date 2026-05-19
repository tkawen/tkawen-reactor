//! Maud page templates for id.tkawen.com.

use crate::brand;
use maud::{html, Markup, PreEscaped, DOCTYPE};

fn head_block(title: &str) -> Markup {
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
            meta name="color-scheme" content="dark";
            meta name="theme-color" content="#020617";
            meta name="robots" content="noindex,nofollow";
            title { (title) }
            link rel="icon" type="image/svg+xml" href="https://brand.tkawen.com/parent/tkawen-mark.svg";
            link rel="preconnect" href="https://fonts.googleapis.com";
            link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
            link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800;900&family=Cairo:wght@400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;700&display=swap";
            style { (PreEscaped(brand::CSS)) }
        }
    }
}

fn brand_block() -> Markup {
    html! {
        div.brand-block {
            (PreEscaped(brand::TKAWEN_MARK))
            span.brand-wordmark { "tkawen" }
            span.brand-sub { "ID · دخول موحّد" }
        }
    }
}

fn footer_apps() -> Markup {
    html! {
        div.apps-grid {
            div.app-icon { "MyStoq" }
            div.app-icon { "LIQAA" }
            div.app-icon { "Certify" }
            div.app-icon { "Intel" }
        }
    }
}

pub fn login_page(success_msg: Option<&str>, error_msg: Option<&str>, already_email: Option<&str>) -> Markup {
    html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            (head_block("TKAWEN ID · دخول موحّد"))
            body {
                div.card {
                    (brand_block())
                    @if let Some(email) = already_email {
                        div.logged-in {
                            div.logged-in-h { "✓ أنت مسجّل دخول" }
                            div.logged-in-email { (email) }
                            br;
                            a href="/logout" { "تسجيل خروج" }
                        }
                    } @else {
                        h1 { "ادخل بريدك للحصول على رابط الدخول" }
                        p.lede { "لا حاجة لكلمة سرّ — نرسل لك رابطاً سحرياً صالحاً 10 دقائق." }
                        form method="post" action="/" autocomplete="on" {
                            label for="email" { "البريد الإلكتروني" }
                            input type="email" id="email" name="email" required autofocus autocomplete="email" placeholder="you@example.com";
                            button type="submit" class="cta" { "أرسل رابط الدخول  ←" }
                            @if let Some(s) = success_msg {
                                div class="msg ok" { (s) }
                            }
                            @if let Some(e) = error_msg {
                                div class="msg err" { (e) }
                            }
                        }
                        div.foot { "الرابط يعمل لـ 10 دقائق · الجلسة 30 يوماً" }
                    }
                    (footer_apps())
                }
            }
        }
    }
}

pub fn verified_page(email: &str, next: &str) -> Markup {
    html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            (head_block("✓ تم الدخول · TKAWEN ID"))
            // Auto-redirect after 1.5s
            meta http-equiv="refresh" content={ "1.5;url=" (next) };
            body {
                div.card {
                    (brand_block())
                    div.verify-result {
                        div.verify-icon.ok { "✓" }
                        div style="font-size:18px;font-weight:800;margin-bottom:10px" { "تم الدخول" }
                        div.verify-email { (email) }
                        p style="font-size:12.5px;color:var(--muted);margin:10px 0 18px" { "سيتم تحويلك خلال لحظة…" }
                        a href=(next) class="verify-back" { "المتابعة  ←" }
                    }
                }
            }
        }
    }
}

pub fn verify_error_page(reason: &str) -> Markup {
    let reason_ar = match reason {
        "bad_format" => "تنسيق الرابط غير صحيح",
        "bad_signature" => "التوقيع غير صحيح — قد يكون الرابط مزوّراً",
        "expired" => "الرابط انتهت صلاحيته (10 دقائق فقط)",
        "bad_email" | "bad_email_b64" | "bad_email_utf8" => "البريد في الرابط غير صحيح",
        _ => "رابط غير صالح",
    };
    html! {
        (DOCTYPE)
        html lang="ar" dir="rtl" {
            (head_block("✗ فشل الدخول · TKAWEN ID"))
            body {
                div.card {
                    (brand_block())
                    div.verify-result {
                        div.verify-icon.err { "✗" }
                        div style="font-size:18px;font-weight:800;margin-bottom:10px" { "فشل الدخول" }
                        p style="color:var(--muted);font-size:13px;margin:0 0 18px;line-height:1.6" { (reason_ar) }
                        a href="/" class="verify-back" { "طلب رابط جديد  ←" }
                    }
                }
            }
        }
    }
}
