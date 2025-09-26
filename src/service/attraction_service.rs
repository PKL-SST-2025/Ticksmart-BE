use crate::{
    db::{attraction_query, event_query},
    errors::AppError,
    models::{ attraction::{AdminCreateAttractionPayload, AdminUpdateAttractionPayload, AssignAttractionPayload}, Attraction, AttractionType, CreateAttractionPayload, UpdateAttractionPayload}, utils::validation,
};
use sqlx::PgPool;


// --- Organizer Services ---
pub async fn create_for_organizer(pool: &PgPool, payload: &CreateAttractionPayload, organizer_id: i32) -> Result<Attraction, AppError> {
    validation::validate_payload(payload)?;
    attraction_query::create_for_organizer(pool, payload, organizer_id).await
}

pub async fn update_for_organizer(pool: &PgPool, id: i32, organizer_id: i32, payload: &UpdateAttractionPayload) -> Result<Attraction, AppError> {
    validation::validate_payload(payload)?;
    attraction_query::update_for_organizer(pool, id, organizer_id, payload).await
}

pub async fn delete_for_organizer(pool: &PgPool, id: i32, organizer_id: i32) -> Result<(), AppError> {
    attraction_query::delete_for_organizer(pool, id, organizer_id).await
}

pub async fn list_by_organizer(pool: &PgPool, organizer_id: i32) -> Result<Vec<Attraction>, AppError> {
    attraction_query::list_by_organizer(pool, organizer_id).await
}

/// Service to add an attraction to an event's lineup.
pub async fn add_to_event(
    pool: &PgPool,
    event_id: i32,
    organizer_id: i32, // ID of the user making the request
    payload: &AssignAttractionPayload,
) -> Result<(), AppError> {
    // Authorization: Check if the user is the organizer of the event.
    let event = event_query::get_by_id(pool, event_id).await?;
    if event.organizer_id != organizer_id {
        return Err(AppError::Forbidden(
            "You are not authorized to modify this event's lineup.".to_string(),
        ));
    }

    attraction_query::add_to_event(pool, event_id, payload).await
}

/// Service to remove an attraction from an event's lineup.
pub async fn remove_from_event(
    pool: &PgPool,
    event_id: i32,
    attraction_id: i32,
    organizer_id: i32, // ID of the user making the request
) -> Result<(), AppError> {
    // Authorization: Check if the user is the organizer of the event.
    let event = event_query::get_by_id(pool, event_id).await?;
    if event.organizer_id != organizer_id {
        return Err(AppError::Forbidden(
            "You are not authorized to modify this event's lineup.".to_string(),
        ));
    }

    attraction_query::remove_from_event(pool, event_id, attraction_id).await
}

// --- Public Services ---
pub async fn list_all_public(pool: &PgPool) -> Result<Vec<Attraction>, AppError> {
    attraction_query::list_all_public(pool).await
}
pub async fn get_by_id_public(pool: &PgPool, id: i32) -> Result<Attraction, AppError> {
    attraction_query::get_by_id_public(pool, id).await
}



// --- NEW: Admin-specific services ---

pub async fn create_by_admin(pool: &PgPool, payload: &AdminCreateAttractionPayload) -> Result<Attraction, AppError> {
    validation::validate_payload(payload)?;
    // A good check here would be to ensure the provided organizer_id exists in the users table.
    attraction_query::create_by_admin(pool, payload).await
}

pub async fn update_by_admin(pool: &PgPool, id: i32, payload: &AdminUpdateAttractionPayload) -> Result<Attraction, AppError> {
    validation::validate_payload(payload)?;
    attraction_query::update_by_admin(pool, id, payload).await
}

pub async fn delete_by_admin(pool: &PgPool, id: i32) -> Result<(), AppError> {
    attraction_query::delete_by_admin(pool, id).await
}