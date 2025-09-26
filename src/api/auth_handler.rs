use crate::errors::AppError;
use crate::models::admin::{Admin, AdminResponse};
use crate::models::auth::{AuthenticatedUser, ForgotPasswordPayload, ForgotPasswordResponse};
use crate::models::response::{ OrganizerResponse, UserMeResponse};
use crate::models::{LoginPayload, LoginResponse}; // Keep LoginResponse for token, but service won't use it directly now.
use crate::models::user::{CreateUserPayload, UpdateRolePayload, User, UserRole};
use crate::service::{admin_service, auth_service, organizer_service, user_service};

use crate::AppState;
use axum::{
    extract::{Path, State},
    response::Response, // Import the Response type
    Extension, Json,
};


use axum_extra::extract::cookie::CookieJar;

/// POST /api/auth/login
pub async fn login(
    State(app_state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Response, AppError> {
    // The service now returns a complete Response with the cookie.
    auth_service::login(&app_state.db_pool, payload).await
}

/// POST /api/auth/register
pub async fn register(
    State(app_state): State<AppState>,
    Json(payload): Json<CreateUserPayload>,
) -> Result<Response, AppError> {
    // The service now returns a complete Response with the cookie.
    auth_service::register(&app_state.db_pool, payload).await
}

/// POST /api/auth/logout
pub async fn logout() -> Result<Response, AppError> {
    // The service now returns a complete Response that clears the cookie.
    auth_service::logout().await
}


/// GET /api/auth/me
/// Fetches the profile for the currently authenticated USER or ORGANIZER.
/// This route must be protected by the standard `auth_guard`.
pub async fn get_user_me(
    Extension(auth_user): Extension<AuthenticatedUser>,
    State(app_state): State<AppState>,
) -> Result<Json<UserMeResponse>, AppError> {
    // 1. Authorization: Ensure the token is for a 'user' or 'organizer'.
    // The `auth_guard` already checks for banned status.
    if auth_user.role != "user" && auth_user.role != "organizer" && auth_user.role != "attendee" {
        return Err(AppError::Forbidden("Access denied.".to_string()));
    }

    // 2. Fetch the base user data, which now includes `currently_boarding`.
    let base_user = user_service::get_by_id(&app_state.db_pool, auth_user.id).await?;

    // 3. Check for an organizer profile.
    let organizer_profile = organizer_service::find_by_user_id(&app_state.db_pool, auth_user.id).await?;

    // 4. Build the response with all the necessary data.
    let response = UserMeResponse {
        id: base_user.id,
        email: base_user.email,
        username: base_user.username,
        is_banned: base_user.is_banned,
        role: base_user.role.to_string(),
        currently_boarding: base_user.currently_boarding, // Include the boarding status
        organizer_profile,
    };

    Ok(Json(response))
}

// NOTE: get_auth_token is likely no longer needed if you are using HttpOnly cookies
// and the frontend doesn't need to read the token directly.
// If you still need a way for the frontend to get some token for other purposes,
// you might keep it, but it's separate from the main HttpOnly auth flow.
// I'll leave it here commented out. If you need it, you'll need to adapt it.
/// GET /api/auth/token
pub async fn get_auth_token(jar: CookieJar) -> (CookieJar, String) {
    let token = jar
        .get("auth-token") // The name of your HttpOnly auth cookie
        .map(|cookie| cookie.value().to_string())
        .unwrap_or_default();
    
    (jar, token)
}

/// Handler for a user to request a password reset code.
/// It returns the code in the response body for a frontend service ("mail js") to use.
#[tracing::instrument(skip(app_state, payload))]
pub async fn forgot_password(
    State(app_state): State<AppState>,
    Json(payload): Json<ForgotPasswordPayload>,
) -> Result<Json<ForgotPasswordResponse>, AppError> {
    // Call the service which handles validation, code generation, and DB update.
    let reset_code =
        auth_service::request_password_reset(&app_state.db_pool, payload).await?;

    let response = ForgotPasswordResponse {
        message: "If an account with this email exists, a password reset code has been generated.".to_string(),
        reset_code, // Return the code
    };

    Ok(Json(response))
}


/// POST /api/auth/admin/login
/// Handles login for an administrator.
pub async fn admin_login(
    State(app_state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Response, AppError> {
    // This simply calls the dedicated admin_login service function.
    // The service handles all logic: validation, auth, and cookie creation.
    auth_service::admin_login(&app_state.db_pool, payload).await
}

/// GET /api/admin/me
/// Fetches the profile for the currently authenticated ADMIN.
/// This route must be protected by BOTH `auth_guard` AND `admin_guard`.
pub async fn get_admin_me(
    Extension(auth_user): Extension<AuthenticatedUser>,
    State(app_state): State<AppState>,
) -> Result<Json<Admin>, AppError> {
    // The admin_guard has already verified the role is 'admin'.
    // We just need to fetch the admin's profile from the `admins` table.
    let admin_profile = admin_service::get_by_id(&app_state.db_pool, auth_user.id)
        .await?
        .ok_or_else(|| AppError::Sqlx(sqlx::Error::RowNotFound))?;
        
    Ok(Json(admin_profile))
}

/// POST /api/auth/become-organizer
/// Allows an authenticated user to upgrade their role from 'attendee' to 'organizer'.
/// This action is idempotent; if the user is already an organizer, it succeeds without change.
pub async fn become_organizer_handler(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>, // Get the current user from the auth token
) -> Result<Json<User>, AppError> {
    // 1. Get the current user's ID from the token claims. This is secure because
    //    the user can only affect their own account.
    let user_id = auth_user.id;

    // Optional but good practice: Fetch the user to check their current role.
    let current_user = user_service::get_by_id(&app_state.db_pool, user_id).await?;
    if current_user.role == UserRole::Organizer {
        // If they are already an organizer, just return their current profile.
        // This makes the endpoint idempotent.
        return Ok(Json(current_user));
    }

    // 2. Call the existing service to update the role to 'organizer'.
    let updated_user =
        user_service::update_user_role(&app_state.db_pool, user_id, UserRole::Organizer).await?;

    // 3. Return the full, updated user object.
    Ok(Json(updated_user))
}

