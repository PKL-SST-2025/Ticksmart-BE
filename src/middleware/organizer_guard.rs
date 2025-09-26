use crate::{errors::AppError, models::auth::AuthenticatedUser};
use axum::{
    extract::{Extension, Request},
    middleware::Next,
    response::Response,
};

/// A guard that runs AFTER `auth_guard`.
/// It checks if the `AuthenticatedUser` has the 'organizer' role.
/// This also implicitly allows admins, as they are a higher permission level.
pub async fn organizer_guard(
    Extension(auth_user): Extension<AuthenticatedUser>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    // An admin can do anything an organizer can do.
    if auth_user.role == "organizer" || auth_user.role == "admin" {
        Ok(next.run(request).await)
    } else {
        Err(AppError::Forbidden(
            "Organizer access is required for this resource.".to_string(),
        ))
    }
}