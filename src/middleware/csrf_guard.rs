// File: src/middleware/csrf_guard.rs (or wherever you place your middleware)

use axum::{
    body::{to_bytes, Body},
    extract::Request,
    http::{Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use serde_json::Value;
use crate::utils::csrf;
use crate::{api::csrf_handler::CsrfPayload, errors::AppError};
use std::mem;
use tracing::info; 

/// An Axum middleware for verifying a CSRF token from the `X-CSRF-Token` header.
pub async fn csrf_guard(req: Request, next: Next) -> Result<Response, AppError> {
    // --- Step 1: Bypass check for safe methods (Unchanged) ---
    let method = req.method();
    if *method == Method::GET || *method == Method::HEAD || *method == Method::OPTIONS {
        return Ok(next.run(req).await);
    }

    // --- Step 2: Extract the raw token from the X-CSRF-Token header (Unchanged) ---
    let raw_token_from_header = req.headers()
        .get("X-CSRF-Token")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| {
            tracing::warn!("CSRF guard rejected: Missing X-CSRF-Token header.");
            AppError::InvalidCsrfToken
        })?;

    // --- THIS IS THE FIX ---
    // --- Step 3: Manually get the entire `cookie` header as a raw string ---
    let cookie_header = req.headers()
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok());

    // --- Step 4: Verify the tokens using the raw header string ---
    if !csrf::verify_csrf_token(cookie_header, raw_token_from_header) {
        // The `verify_csrf_token` function now handles its own detailed logging.
        return Err(AppError::InvalidCsrfToken);
    }

    tracing::debug!("CSRF token verified successfully for path: {}", req.uri().path());
    
    Ok(next.run(req).await)
}