use crate::errors::AppError;
use crate::utils::csrf;
use axum::{http::StatusCode, response::IntoResponse, Json};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct CsrfTokenResponse {
    pub csrf_token: String,
}

// THE FIX: Renamed this to be more generic for a JSON payload.
#[derive(Deserialize)]
pub struct CsrfPayload {
    pub csrf_token: String,
}

/// GET /api/csrf/token
/// Forget any existing CSRF cookie and create a fresh one
pub async fn get_csrf_token(jar: CookieJar) -> (CookieJar, Json<CsrfTokenResponse>) {
    // --- THIS IS THE FIX ---
    // 1. Create a fresh CSRF cookie and get the new jar and raw token.
    //    The `create_csrf_cookie` function will handle the removal of the old cookie.
    let (new_jar, raw_token) = csrf::create_csrf_cookie(jar);

    // 2. Return the NEW jar and the JSON response.
    //    Axum will now use `new_jar` to construct the `Set-Cookie` headers,
    //    which will include both the instruction to clear the old cookie
    //    and set the new one.
    (new_jar, Json(CsrfTokenResponse { csrf_token: raw_token }))
}

