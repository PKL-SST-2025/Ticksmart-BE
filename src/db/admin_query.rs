// File: src/db/admin_query.rs

// src/services/admin_service.rs

use sqlx::PgPool;
use crate::{
    models::admin::Admin,
    errors::AppError
};

// A lightweight struct to fetch only the necessary data for admin authentication.
pub struct AdminAuthData {
    pub id: i32,
    pub password_hash: String,
}

/// Fetches essential authentication data for an admin by their email.
pub async fn get_auth_data_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<AdminAuthData, AppError> {
    sqlx::query_as!(
        AdminAuthData,
        "SELECT id, password_hash FROM admins WHERE email = $1 AND is_active = true",
        email
    )
    .fetch_one(pool)
    .await
    // Map RowNotFound to InvalidCredentials for security (don't reveal if email exists)
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AppError::InvalidCredentials,
        _ => AppError::Sqlx(e),
    })
}

/// Fetches an admin's public profile data by their ID.
pub async fn get_by_id(pool: &PgPool, admin_id: i32) -> Result<Option<Admin>, AppError> {
    let admin = sqlx::query_as!(
        Admin,
        r#"
        SELECT id, email, username, password_hash, role as "role: _", is_active, created_at, last_login_at
        FROM admins 
        WHERE id = $1
        "#,
        admin_id
    )
    .fetch_optional(pool)
    .await?;

    Ok(admin)
}

/// Finds an admin by their unique email address.
/// Returns Ok(None) if no admin with that email exists.
pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<Admin>, AppError> {
    let admin = sqlx::query_as!(
        Admin,
        r#"
        SELECT id, email, username, password_hash, role as "role: _", is_active, created_at, last_login_at
        FROM admins 
        WHERE email = $1
        "#,
        email
    )
    .fetch_optional(pool)
    .await?;

    Ok(admin)
}

#[derive(sqlx::FromRow)]
pub struct AdminStatus {
    pub is_active: bool,
    // Admins might have an `is_active` flag instead of `is_banned`
}

pub async fn get_admin_status(pool: &PgPool, admin_id: i32) -> Result<AdminStatus, AppError> {
    sqlx::query_as!(
        AdminStatus,
        "SELECT is_active FROM admins WHERE id = $1",
        admin_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}