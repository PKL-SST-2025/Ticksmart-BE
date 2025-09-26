use crate::db::{admin_query, user_query};
use crate::service::auth_service;
use crate::utils::jwt;
use crate::AppState;
use crate::{config::CONFIG, models::auth::AuthenticatedUser};
use crate::errors::AppError;
use crate::models::TokenClaims; // Assumes TokenClaims now has a `role: String` field
use axum::{
    extract::Request,
    extract::State,
    http::{header, HeaderValue},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;
use jsonwebtoken::{decode, DecodingKey, Validation};

/// Primary authentication middleware. It intelligently checks for a Bearer token,
/// then the admin cookie, then the user cookie. It validates the token, checks
/// the user's status in the database, and rejects banned/inactive users.
pub async fn auth_guard(
    State(app_state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    // --- STEP 1: Extract the token from the most appropriate source ---
    let token = get_token_from_header(req.headers().get(header::AUTHORIZATION))
        .or_else(|_| {
            // If no Bearer token, check for cookies
            let headers = req.headers().clone();
            let jar = CookieJar::from_headers(&headers);
            
            // Prioritize the admin cookie
            jar.get(auth_service::ADMIN_AUTH_COOKIE_NAME)
                .or_else(|| jar.get(auth_service::USER_AUTH_COOKIE_NAME))
                .map(|cookie| cookie.value().to_string())
                .ok_or(AppError::AuthFailTokenNotFound)
        })?;

    // 3. Decode the token using our unified utility.
    let claims = jwt::decode_jwt(&token)?;

    let principal_id: i32 = claims.sub.parse().map_err(|_| AppError::AuthFailInvalidToken)?;

    // --- STEP 3: Perform live database check for status (Unchanged) ---
    match claims.role.as_str() {
        "user" | "organizer" => {
            let user_status = user_query::get_user_status(&app_state.db_pool, principal_id).await?;
            if user_status.is_banned {
                return Err(AppError::Forbidden("Your account has been suspended.".to_string()));
            }
        }
        "admin" => {
            let admin_status = admin_query::get_admin_status(&app_state.db_pool, principal_id).await?;
            if !admin_status.is_active {
                return Err(AppError::Forbidden("Your administrator account is inactive.".to_string()));
            }
        }
        _ => return Err(AppError::AuthFailInvalidToken),
    }
    
    // --- STEP 4: If all checks pass, insert the user and proceed (Unchanged) ---
    let authenticated_user = AuthenticatedUser {
        id: principal_id,
        role: claims.role,
    };
    req.extensions_mut().insert(authenticated_user);

    Ok(next.run(req).await)
}

// --- Helper function for Bearer token (Unchanged) ---
fn get_token_from_header(header: Option<&HeaderValue>) -> Result<String, AppError> {
    let header = header.ok_or(AppError::AuthFailTokenNotFound)?;
    let header_str = header.to_str().map_err(|_| AppError::AuthFailInvalidToken)?;
    let parts: Vec<&str> = header_str.split_whitespace().collect();
    if parts.len() == 2 && parts[0] == "Bearer" {
        Ok(parts[1].to_string())
    } else {
        Err(AppError::AuthFailInvalidToken)
    }
}