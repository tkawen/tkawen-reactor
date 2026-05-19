//! HMAC-SHA256 stateless tokens.
//!
//! Format: b64url(email).expiry.nonce.b64url(hmac)
//! Same format as the PHP /id/login.php so cookies stay compatible across
//! the PHP and Rust front-ends during migration.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub fn now_unix() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn b64url(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn b64url_decode(s: &str) -> Result<Vec<u8>, &'static str> {
    URL_SAFE_NO_PAD.decode(s).map_err(|_| "bad_b64")
}

pub fn sign(email: &str, ttl_seconds: u64, secret: &str) -> String {
    let exp = now_unix() + ttl_seconds;
    let mut nonce_bytes = [0u8; 8];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = hex::encode(nonce_bytes);
    let payload = format!("{}.{}.{}", b64url(email.as_bytes()), exp, nonce);

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(payload.as_bytes());
    let sig = mac.finalize().into_bytes();
    let sig_b64 = b64url(&sig);

    format!("{}.{}", payload, sig_b64)
}

pub fn hmac_hex(body: &str, secret: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(body.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn verify(token: &str, secret: &str) -> Result<String, &'static str> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 4 {
        return Err("bad_format");
    }
    let (email_b64, exp_str, nonce, sig_b64) = (parts[0], parts[1], parts[2], parts[3]);

    let payload = format!("{}.{}.{}", email_b64, exp_str, nonce);
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_| "bad_secret")?;
    mac.update(payload.as_bytes());
    let expected = b64url(&mac.finalize().into_bytes());

    // Constant-time comparison via subtle::ConstantTimeEq would be ideal; for
    // now use a length-then-equality check (both b64 strings are fixed length).
    if expected.len() != sig_b64.len() || !constant_time_eq(expected.as_bytes(), sig_b64.as_bytes()) {
        return Err("bad_signature");
    }

    let exp: u64 = exp_str.parse().map_err(|_| "bad_exp")?;
    if exp < now_unix() {
        return Err("expired");
    }

    let email_bytes = b64url_decode(email_b64).map_err(|_| "bad_email_b64")?;
    let email = String::from_utf8(email_bytes).map_err(|_| "bad_email_utf8")?;
    if !email.contains('@') {
        return Err("bad_email");
    }
    Ok(email)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() { return false; }
    let mut diff: u8 = 0;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}
