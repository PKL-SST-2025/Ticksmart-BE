// File: src/middleware/admin_guard.rs

use crate::errors::AppError;
use crate::models::auth::AuthenticatedUser;
use axum::response::Response;
use axum::Extension;
use axum::{
    extract::Request,
    middleware::Next,
};
use axum::body::Body;

/// A guard that runs AFTER `auth_guard`.
/// It checks if the `AuthenticatedUser` in the request extensions has the 'admin' role.
pub async fn admin_guard(
    // It extracts the AuthenticatedUser that was inserted by the auth_guard
    Extension(auth_user): Extension<AuthenticatedUser>,
    request: Request, // We still need the request to pass it on
    next: Next,
) -> Result<Response, AppError> {
    if auth_user.role == "admin" {
        // Role is correct, proceed to the handler.
        Ok(next.run(request).await)
    } else {
        // Role is incorrect, reject with 403 Forbidden.
        Err(AppError::Forbidden(
            "Administrator access is required for this resource.".to_string(),
        ))
    }
}