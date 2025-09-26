use crate::{
    db::venue_query,
    errors::AppError,
    models::venue::{AdminCreateVenuePayload, AdminUpdateVenuePayload, CreateVenuePayload, UpdateVenuePayload, Venue},
    utils::validation,
};
use sqlx::PgPool;

pub async fn create_by_admin(pool: &PgPool, payload: &AdminCreateVenuePayload) -> Result<Venue, AppError> {
    validation::validate_payload(payload)?;
    // A good check here would be to ensure the provided organizer_id exists in the users table.
    // For simplicity, we'll rely on the database's foreign key constraint for now.
    venue_query::create_by_admin(pool, payload).await
}

pub async fn update_by_admin(pool: &PgPool, id: i32, payload: &AdminUpdateVenuePayload) -> Result<Venue, AppError> {
    validation::validate_payload(payload)?;
    venue_query::update_by_admin(pool, id, payload).await
}

pub async fn delete_by_admin(pool: &PgPool, id: i32) -> Result<(), AppError> {
    venue_query::delete_admin(pool, id).await
}

pub async fn list_all_by_admin(pool: &PgPool) -> Result<Vec<Venue>, AppError> {
    venue_query::list_all_admin(pool).await
}

pub async fn get_by_id_admin(pool: &PgPool, id: i32) -> Result<Venue, AppError> {
    venue_query::get_by_id_admin(pool, id).await
}


pub async fn create_for_organizer(pool: &PgPool, payload: &CreateVenuePayload, organizer_id: i32) -> Result<Venue, AppError> {
    validation::validate_payload(payload)?;
    venue_query::create(pool, payload, organizer_id).await
}

pub async fn update_for_organizer(pool: &PgPool, id: i32, organizer_id: i32, payload: &UpdateVenuePayload) -> Result<Venue, AppError> {
    validation::validate_payload(payload)?;
    // The ownership check is now handled directly and efficiently in the database query
    venue_query::update_for_organizer(pool, id, organizer_id, payload).await
}

pub async fn delete_for_organizer(pool: &PgPool, id: i32, organizer_id: i32) -> Result<(), AppError> {
    venue_query::delete_for_organizer(pool, id, organizer_id).await
}

pub async fn list_by_organizer(pool: &PgPool, organizer_id: i32) -> Result<Vec<Venue>, AppError> {
    venue_query::list_by_organizer(pool, organizer_id).await
}


/// Service to list all publicly visible (active) venues.
pub async fn list_all_public(pool: &PgPool) -> Result<Vec<Venue>, AppError> {
    venue_query::list_all_public(pool).await
}

/// Service to fetch a single publicly visible (active) venue by its ID.
pub async fn get_by_id_public(pool: &PgPool, id: i32) -> Result<Venue, AppError> {
    venue_query::get_by_id_public(pool, id).await
}