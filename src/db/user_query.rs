// File: src/db/user_query.rs

use crate::{errors::AppError, models::user::{AdminUpdateUserPayload, User, UserRole, UserUpdateProfilePayload}, service::auth_service};
use chrono::{DateTime, Utc};
use sqlx::{Executor, PgPool, Postgres};


// A private struct used only for authentication.
pub struct UserAuthData {
    pub id: i32,
    pub password_hash: String,
}

/// This is more efficient than fetching the entire User object.
pub struct UserByResetToken {
    pub id: i32,
    pub password_reset_expires_at: Option<DateTime<Utc>>,
}




/// Fetches a single user from the database by their ID.
pub async fn get_by_id<'e, E: sqlx::Executor<'e, Database = Postgres>>(
    executor: E,
    user_id: i32,
) -> Result<User, AppError> {
    let user = sqlx::query_as!(
        User,
        // The problem is likely in THIS SELECT statement's columns
        r#"
            SELECT id, email, username, password_hash, role as "role: _", created_at, password_reset_token, password_reset_expires_at, stripe_customer_id, is_banned, currently_boarding FROM users WHERE id = $1
        "#,
        user_id
    )
    .fetch_one(executor)
    .await?; // If fetch_one finds no row, it returns RowNotFound
    Ok(user)
}


/// Creates a new user in the database and returns the created user record.
// This function should already be generic over Executor if it's called within a transaction elsewhere.
// If not, it can remain `&PgPool`. But it's good practice for atomic operations.
// For now, let's assume it *might* be called in transaction, so make it generic.
/// Creates a new user in the database.
pub async fn create(
    pool: &PgPool,
    username: &str,
    email: &str,
    password_hash: &str,
    role: UserRole,
    currently_boarding: bool,
) -> Result<User, AppError> {
    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (username, email, password_hash, role, currently_boarding) 
        VALUES ($1, $2, $3, $4, $5) 
        RETURNING id, email, username, password_hash, role as "role: _", created_at, password_reset_token, password_reset_expires_at, stripe_customer_id, is_banned, currently_boarding
        "#,
        username,
        email,
        password_hash,
        role as UserRole, 
        currently_boarding
    )
    .fetch_one(pool)
    .await?;
    Ok(user)
}

/// Checks if a user exists with either the given email or username.
pub async fn find_by_email_or_username(pool: &PgPool, email: &str, username: &str) -> Result<Option<User>, AppError> {
    let user = sqlx::query_as!(
        User,
        r#"SELECT id, email, username, password_hash, role as "role: _", created_at, password_reset_token, password_reset_expires_at, stripe_customer_id, is_banned, currently_boarding FROM users WHERE email = $1 OR username = $2"#,
        email,
        username
    )
    .fetch_optional(pool)
    .await?;
    Ok(user)
}


/// Checks if a user exists with  the given email 
pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, AppError> {
    let user = sqlx::query_as!(
        User,
        r#"SELECT id, email, username, password_hash, role as "role: _", created_at, password_reset_token, password_reset_expires_at, stripe_customer_id, is_banned, currently_boarding FROM users WHERE email = $1"#,
        email,
    )
    .fetch_optional(pool)
    .await?;
    Ok(user)
}


/// Fetches essential authentication data for a user by their email.
pub async fn get_auth_data_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<UserAuthData, AppError> {
    let user_auth_data = sqlx::query_as!(
        UserAuthData,
        "SELECT id, password_hash FROM users WHERE email = $1",
        email
    )
    .fetch_one(pool)
    .await?;

    Ok(user_auth_data)
}


/// Inserts a batch of new users into the database in a single, efficient query.
pub async fn create_bulk(
    pool: &PgPool,
    emails: Vec<String>,
    password_hashes: Vec<String>,
) -> Result<usize, AppError> {
    let rows_affected = sqlx::query!(
        "INSERT INTO users (email, password_hash) SELECT * FROM UNNEST($1::varchar[], $2::varchar[])",
        &emails,
        &password_hashes
    )
    .execute(pool)
    .await?
    .rows_affected();

    Ok(rows_affected as usize)
}

/// This will return a `RowNotFound` error if the token is invalid, which is handled
/// by our `AppError` enum to become a 404 Not Found response.
pub async fn get_user_by_reset_token(
    pool: &PgPool,
    token: &str,
) -> Result<UserByResetToken, AppError> {
    sqlx::query_as!(
        UserByResetToken,
        "SELECT id, password_reset_expires_at FROM users WHERE password_reset_token = $1",
        token
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}

/// It is critical to nullify the token fields to prevent the same token from being reused.
pub async fn update_password_and_clear_token(
    pool: &PgPool,
    user_id: i32,
    new_hash: &str,
) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE users
         SET password_hash = $1, password_reset_token = NULL, password_reset_expires_at = NULL
         WHERE id = $2",
        new_hash,
        user_id
    )
    .execute(pool)
    .await?;
    Ok(())
}




/// Sets a password reset OTP code and its expiration for a user identified by their email.
pub async fn set_password_reset_token(
    pool: &PgPool,
    email: &str,
    token: &str, // The 6-digit code
    expires_at: DateTime<Utc>,
) -> Result<(), AppError> {
    let result = sqlx::query!(
        "UPDATE users SET password_reset_token = $1, password_reset_expires_at = $2 WHERE email = $3",
        token,
        expires_at,
        email
    )
    .execute(pool)
    .await?;

    // Check if any row was actually updated.
    // This is a security measure to prevent leaking whether an email exists in the system.
    // The request will succeed from the user's perspective, but no email will be sent.
    if result.rows_affected() == 0 {
        tracing::warn!("Password reset requested for non-existent email: {}", email);
        // We return RowNotFound, which our error handler will treat as a 404, but
        // the service layer will handle this gracefully.
        return Err(AppError::Sqlx(sqlx::Error::RowNotFound));
    }

    Ok(())
}

/// A lightweight struct to fetch only the data needed for OTP verification.
pub struct UserForOtpVerification {
    pub id: i32,
    pub password_reset_token: Option<String>,
    pub password_reset_expires_at: Option<DateTime<Utc>>,
}

/// Fetches a user's ID and reset token info by their email.
pub async fn get_user_for_otp_verification(
    pool: &PgPool,
    email: &str,
) -> Result<UserForOtpVerification, AppError> {
    sqlx::query_as!(
        UserForOtpVerification,
        "SELECT id, password_reset_token, password_reset_expires_at FROM users WHERE email = $1",
        email
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}

/// Updates a user's password hash and, crucially, clears the OTP fields to prevent reuse.
pub async fn update_password_and_clear_otp(
    pool: &PgPool,
    user_id: i32,
    new_hash: &str,
) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE users
         SET password_hash = $1, password_reset_token = NULL, password_reset_expires_at = NULL
         WHERE id = $2",
        new_hash,
        user_id
    )
    .execute(pool)
    .await?;
    Ok(())
}


/// Updates the role of a user identified by their ID.
/// Returns the updated User object.
pub async fn update_role(pool: &PgPool, user_id: i32, new_role: UserRole) -> Result<User, AppError> {
    let user = sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET role = $1
        WHERE id = $2
        RETURNING id, email, username, password_hash, role as "role: _", created_at, password_reset_token, password_reset_expires_at, stripe_customer_id, is_banned, currently_boarding
        "#,
        new_role as UserRole, // Cast the enum to its database type
        user_id
    )
    .fetch_one(pool) // Use fetch_one to ensure a user was actually updated. Will return RowNotFound if the user_id is invalid.
    .await?;

    Ok(user)
}

pub async fn update(pool: &PgPool, user_id: i32, payload: &AdminUpdateUserPayload) -> Result<User, AppError> {
    // Note: We only update the password_hash if a new password is provided.
    // This requires a bit more logic than a simple COALESCE.
    
    // Start by fetching the current user to get the existing password hash
    let mut user = get_by_id(pool, user_id).await?;

    // Prepare the new values, using existing ones as fallbacks
    let new_username = payload.username.as_deref().unwrap_or(&user.username);
    let new_email = payload.email.as_deref().unwrap_or(&user.email);
    let new_role = payload.role.unwrap_or(user.role);
    
    // Hash the new password ONLY if it's provided in the payload
    let new_password_hash = if let Some(new_password) = &payload.password {
        auth_service::hash_password(new_password).await?
    } else {
        user.password_hash.clone() // Otherwise, keep the old hash
    };

    // Execute the final update query
    sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET username = $1, email = $2, role = $3, password_hash = $4
        WHERE id = $5
        RETURNING id, email, username, password_hash, role as "role: _", created_at, password_reset_token, password_reset_expires_at, stripe_customer_id, is_banned, currently_boarding
        "#,
        new_username,
        new_email,
        new_role as UserRole,
        new_password_hash,
        user_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}

// --- THIS IS THE NEW "DELETE" FUNCTION ---
pub async fn delete(pool: &PgPool, user_id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM users WHERE id = $1", user_id)
        .execute(pool)
        .await?;
        
    if result.rows_affected() == 0 {
        Err(AppError::Sqlx(sqlx::Error::RowNotFound))
    } else {
        Ok(())
    }
}

// --- THIS IS THE NEW "LIST ALL" FUNCTION ---
pub async fn list_all(pool: &PgPool) -> Result<Vec<User>, AppError> {
    sqlx::query_as!(
        User,
        r#"SELECT id, email, username, password_hash, role as "role: _", created_at, password_reset_token, password_reset_expires_at, stripe_customer_id, is_banned, currently_boarding FROM users ORDER BY created_at DESC"#
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}


/// Fetches only the stripe_customer_id for a given user.
/// This is more efficient than fetching the whole user object.
pub async fn get_stripe_customer_id(pool: &PgPool, user_id: i32) -> Result<Option<String>, AppError> {
    let record = sqlx::query!(
        "SELECT stripe_customer_id FROM users WHERE id = $1",
        user_id
    )
    .fetch_one(pool)
    .await?;

    // The field itself is nullable, so this returns Option<String>
    Ok(record.stripe_customer_id)
}

// --- THIS IS THE NEW "SET CUSTOMER ID" FUNCTION ---
/// Updates the stripe_customer_id for a given user.
pub async fn set_stripe_customer_id(pool: &PgPool, user_id: i32, stripe_customer_id: &str) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE users SET stripe_customer_id = $1 WHERE id = $2",
        stripe_customer_id,
        user_id
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn set_boarding_status(pool: &PgPool, user_id: i32, currently_boarding: bool) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE users SET currently_boarding = $1 WHERE id = $2",
        currently_boarding,
        user_id
    )
    .execute(pool)
    .await?;

    Ok(())
}


#[derive(sqlx::FromRow)]
pub struct UserStatus {
    pub is_banned: bool,
    // You could add other status fields here in the future, like `is_active`.
}

/// Fetches the status of a user by their ID.
pub async fn get_user_status(pool: &PgPool, user_id: i32) -> Result<UserStatus, AppError> {
    sqlx::query_as!(
        UserStatus,
        "SELECT is_banned FROM users WHERE id = $1",
        user_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from) // Will correctly return RowNotFound if user was deleted
}

// --- THIS IS THE NEW "UPDATE PROFILE" FUNCTION for a user ---
/// Updates a user's own profile information. Conditionally updates the password.
pub async fn update_profile(pool: &PgPool, user_id: i32, payload: &UserUpdateProfilePayload) -> Result<User, AppError> {
    // 1. Fetch the current user to get the existing password hash as a fallback.
    let user = get_by_id(pool, user_id).await?;

    // 2. Prepare the new values, using existing ones if a field was not provided in the payload.
    let new_username = payload.username.as_deref().unwrap_or(&user.username);
    let new_email = payload.email.as_deref().unwrap_or(&user.email);
    
    // 3. Hash the new password ONLY if it's provided in the payload.
    let new_password_hash = if let Some(new_password) = &payload.password {
        // If a new password is provided and it's not empty, hash it.
        if !new_password.is_empty() {
            auth_service::hash_password(new_password).await?
        } else {
            // If an empty password string is sent, keep the old hash.
            user.password_hash
        }
    } else {
        // If the password field is None, keep the old hash.
        user.password_hash
    };

    // 4. Execute the final update query. Note that it does NOT update the `role`.
    sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET username = $1, email = $2, password_hash = $3
        WHERE id = $4
        RETURNING id, email, username, password_hash, role as "role: _", created_at, 
                  password_reset_token, password_reset_expires_at, is_banned, currently_boarding, stripe_customer_id
        "#,
        new_username,
        new_email,
        new_password_hash,
        user_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}