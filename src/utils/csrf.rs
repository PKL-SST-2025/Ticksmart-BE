use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use cookie::{Key, SignedJar};
use rand::{distributions::Alphanumeric, Rng};
use sha2::{Digest, Sha256};

use crate::config::CONFIG;

pub const CSRF_COOKIE_NAME: &str = "csrf-token";


/// Generates a secure, random 32-character alphanumeric token.
fn generate_token() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect()
}

/// Hashes a token using SHA-256.
fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// Creates a new CSRF cookie and returns the jar and the raw (unhashed) token.
pub fn create_csrf_cookie(jar: CookieJar) -> (CookieJar, String) {
    let raw_token = generate_token();
    let hashed_token = hash_token(&raw_token);
        
    let new_cookie = Cookie::build((CSRF_COOKIE_NAME, hashed_token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(cfg!(not(debug_assertions)))
        .finish();

    // --- THIS IS THE DEFINITIVE FIX ---
    // 1. First, create a new jar by removing the old cookie.
    //    `Cookie::named()` creates a cookie stub that `jar.remove()` can use to find
    //    and expire the cookie with the matching name and default path.
    let jar_with_removed_cookie = jar.remove(Cookie::named(CSRF_COOKIE_NAME));
    
    // 2. Then, add the new cookie to that modified jar.
    let final_jar = jar_with_removed_cookie.add(new_cookie);

    (final_jar, raw_token)
}



/// Verifies a raw token from a request against the hashed token in the cookie jar.

/// Verifies a raw token from a request against the hashed token found in the raw cookie header.
pub fn verify_csrf_token(cookie_header: Option<&str>, raw_token_from_request: &str) -> bool {
    // 1. Manually parse the `cookie` header string to find our specific cookie's value.
    let stored_hashed_token = cookie_header
        .and_then(|header| {
            // Split by ';' and find the part that starts with "csrf-token="
            header.split(';').find_map(|cookie_part| {
                let mut parts = cookie_part.trim().splitn(2, '=');
                if parts.next()? == CSRF_COOKIE_NAME {
                    parts.next()
                } else {
                    None
                }
            })
        });

    // 2. Check if we actually found the token in the header.
    let stored_hashed_token = match stored_hashed_token {
        Some(token) => token,
        None => {
            tracing::warn!("CSRF verification failed: The '{}' cookie was not found in the request header.", CSRF_COOKIE_NAME);
            return false;
        }
    };

    // 3. Hash the raw token that the client sent in the X-CSRF-Token header.
    let hashed_token_from_request = hash_token(raw_token_from_request);

    // 4. Securely compare the two hashes.
    if constant_time_eq::constant_time_eq(
        stored_hashed_token.as_bytes(),
        hashed_token_from_request.as_bytes(),
    ) {
        true
    } else {
        tracing::warn!(
            "CSRF verification failed: HASH MISMATCH. Stored in cookie: [{}], From header (re-hashed): [{}]",
            stored_hashed_token,
            hashed_token_from_request
        );
        false
    }
}