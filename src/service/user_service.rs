// File: src/service/user_service.rs

use crate::db::user_query;
use crate::errors::AppError;
use crate::models::user::{AdminUpdateUserPayload, CreateUserPayload, ResetPasswordPayload, User, UserRole, UserUpdateProfilePayload};
use crate::service::auth_service;
use crate::utils::validation; // Import the validation module
use itertools::Itertools;
use sqlx::PgPool;

/// A simple pass-through service function to get a user by ID.
pub async fn get_by_id(pool: &PgPool, id: i32) -> Result<User, AppError> {
    user_query::get_by_id(pool, id).await
}

/// The service function for creating a user.
/// It now uses the centralized validation logic.
pub async fn create(pool: &PgPool, payload: CreateUserPayload) -> Result<User, AppError> {
    validation::validate_payload(&payload)?;

    // Hash the password
    let password_hash = auth_service::hash_password(&payload.password).await?;

    // --- THIS IS THE FIX ---
    // The role must be passed to the query. For attendee, we'll default to attendee.
    let role = payload.role.unwrap_or(UserRole::Attendee);

    // Now, call the query with all the required arguments
    user_query::create(
        pool,
        &payload.username,
        &payload.email,
        &password_hash,
        role,
        false
    ).await
}

/// The service function for creating multiple users in bulk.
/// It also benefits from the streamlined validation.
pub async fn create_bulk(
    pool: &PgPool,
    payloads: Vec<CreateUserPayload>,
) -> Result<usize, AppError> {
    const CHUNK_SIZE: usize = 100;
    let mut total_created = 0;

    for chunk in &payloads.iter().chunks(CHUNK_SIZE) {
        let mut emails = Vec::with_capacity(CHUNK_SIZE);
        let mut password_hashes = Vec::with_capacity(CHUNK_SIZE);

        for payload in chunk {
            // --- Validation Logic ---
            // Validate each payload in the chunk. If any fails, the entire
            // operation is aborted before hitting the database.
            validation::validate_payload(payload)?;

            // --- Core Logic ---
            let hashed_password = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)?;
            emails.push(payload.email.clone());
            password_hashes.push(hashed_password);
        }

        if !emails.is_empty() {
            let created_in_chunk = user_query::create_bulk(pool, emails, password_hashes).await?;
            total_created += created_in_chunk;
        }
    }

    Ok(total_created)
}


// Service function for the password reset logic.
pub async fn reset_password(pool: &PgPool, payload: ResetPasswordPayload) -> Result<(), AppError> {
    // 1. Validate the payload (e.g., strong password, token format).
    validation::validate_payload(&payload)?;

    // 2. Find the user by the token. Returns 404 if token is invalid.
    let user = user_query::get_user_by_reset_token(pool, &payload.token).await?;

    // 3. Check if the token has expired.
    if let Some(expires_at) = user.password_reset_expires_at {
        if chrono::Utc::now() > expires_at {
            return Err(AppError::BadRequest("Password reset token has expired.".to_string()));
        }
    } else {
        return Err(AppError::BadRequest("Invalid password reset token.".to_string()));
    }

    // 4. Hash the new password.
    let new_hashed_password = bcrypt::hash(&payload.new_password, bcrypt::DEFAULT_COST)?;

    // 5. Update the user's password and clear the token in the database.
    user_query::update_password_and_clear_token(pool, user.id, &new_hashed_password).await?;

    Ok(())
}

pub async fn update_user_role(pool: &PgPool, user_id: i32, new_role: UserRole) -> Result<User, AppError> {
    // This is a good place for business logic, e.g., checking if a user
    // has completed necessary steps before becoming an organizer.
    // For now, we'll just call the query.
    
    // The query will return a RowNotFound error if the user_id doesn't exist,
    // which will be automatically converted to a 404 Not Found by our AppError handler.
    user_query::update_role(pool, user_id, new_role).await
}

// --- THIS IS THE NEW "UPDATE" SERVICE ---
pub async fn update(pool: &PgPool, user_id: i32, payload: &AdminUpdateUserPayload) -> Result<User, AppError> {
    validation::validate_payload(payload)?;
    user_query::update(pool, user_id, payload).await
}

// --- THIS IS THE NEW "DELETE" SERVICE ---
pub async fn delete(pool: &PgPool, user_id: i32) -> Result<(), AppError> {
    user_query::delete(pool, user_id).await
}

// --- THIS IS THE NEW "LIST ALL" SERVICE ---
pub async fn list_all(pool: &PgPool) -> Result<Vec<User>, AppError> {
    user_query::list_all(pool).await
}



/// Service for a user to update their own profile.
pub async fn update_profile(pool: &PgPool, user_id: i32, payload: &UserUpdateProfilePayload) -> Result<User, AppError> {
    validation::validate_payload(payload)?;
    user_query::update_profile(pool, user_id, payload).await
}