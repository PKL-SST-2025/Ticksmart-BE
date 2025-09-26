use crate::errors::AppError;
use crate::models::auth::{AuthenticatedUser, ResetPasswordWithOtpPayload};
use crate::models::user::{AdminUpdateUserPayload, BulkCreateResponse, CreateUserPayload, ResetPasswordPayload, User, UserUpdateProfilePayload};
use crate::service::{auth_service, user_service};
use crate::AppState; // Correctly imports AppState
use axum::http::StatusCode;
use axum::Extension;
use axum::{
    extract::{Path, State},
    Json,
};

/// GET /api/admin/users - List all users
pub async fn list_users(State(app_state): State<AppState>) -> Result<Json<Vec<User>>, AppError> {
    let users = user_service::list_all(&app_state.db_pool).await?;
    Ok(Json(users))
}

/// POST /api/admin/users - Create a new user
pub async fn create_user(
    State(app_state): State<AppState>,
    Json(payload): Json<CreateUserPayload>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let user = user_service::create(&app_state.db_pool, payload).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

/// GET /api/admin/users/:id - Get a single user by ID
pub async fn get_user_by_id(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<User>, AppError> {
    let user = user_service::get_by_id(&app_state.db_pool, id).await?;
    Ok(Json(user))
}

/// PATCH /api/admin/users/:id - Update a user's details
pub async fn update_user(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<AdminUpdateUserPayload>,
) -> Result<Json<User>, AppError> {
    let updated_user = user_service::update(&app_state.db_pool, id, &payload).await?;
    Ok(Json(updated_user))
}

/// DELETE /api/admin/users/:id - Delete a user
pub async fn delete_user(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<StatusCode, AppError> {
    user_service::delete(&app_state.db_pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}


/// Handler to reset a user's password using an OTP.
#[tracing::instrument(skip(app_state, payload))]
pub async fn reset_password_with_otp_handler(
    State(app_state): State<AppState>,
    Json(payload): Json<ResetPasswordWithOtpPayload>,
) -> Result<StatusCode, AppError> {
    auth_service::reset_password_with_otp(&app_state.db_pool, payload).await?;
    Ok(StatusCode::NO_CONTENT) 
}

pub async fn update_me(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>, // The authenticated user from the token
    Json(payload): Json<UserUpdateProfilePayload>,
) -> Result<Json<User>, AppError> {
    // The service uses the ID from the token, ensuring a user can only ever update their own profile.
    let updated_user = user_service::update_profile(&app_state.db_pool, auth_user.id, &payload).await?;
    Ok(Json(updated_user))
}
