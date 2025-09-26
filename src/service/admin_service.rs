use sqlx::PgPool;
use crate::{
    db::admin_query,
    errors::AppError,
    models::admin::Admin,
};

pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<Admin>, AppError> {
    // This service simply calls the corresponding query function.
    admin_query::find_by_email(pool, email).await
}

pub async fn get_by_id(pool: &PgPool, admin_id: i32) -> Result<Option<Admin>, AppError> {
    // This now works perfectly because the types align.
    admin_query::get_by_id(pool, admin_id).await
}