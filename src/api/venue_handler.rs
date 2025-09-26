use crate::{
    errors::AppError,
    models::{auth::AuthenticatedUser, venue::{AdminCreateVenuePayload, AdminUpdateVenuePayload, UpdateVenuePayload}, CreateVenuePayload, Venue},
    service::venue_service,
    AppState,
};
use axum::{
    extract::{Path, State}, http::StatusCode, Extension, Json
};

// --- Admin-specific handlers (for /api/admin/venues) ---
pub async fn create_venue_admin(
    State(app_state): State<AppState>,
    Json(payload): Json<AdminCreateVenuePayload>,
) -> Result<(StatusCode, Json<Venue>), AppError> {
    let venue = venue_service::create_by_admin(&app_state.db_pool, &payload).await?;
    Ok((StatusCode::CREATED, Json(venue)))
}

pub async fn update_venue_admin(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<AdminUpdateVenuePayload>,
) -> Result<Json<Venue>, AppError> {
    let venue = venue_service::update_by_admin(&app_state.db_pool, id, &payload).await?;
    Ok(Json(venue))
}

pub async fn delete_venue_admin(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<StatusCode, AppError> {
    venue_service::delete_by_admin(&app_state.db_pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_venues_admin(State(app_state): State<AppState>) -> Result<Json<Vec<Venue>>, AppError> {
    let venues = venue_service::list_all_by_admin(&app_state.db_pool).await?;
    Ok(Json(venues))
}


pub async fn create_venue_organizer(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>,
    Json(payload): Json<CreateVenuePayload>,
) -> Result<(StatusCode, Json<Venue>), AppError> {
    let venue = venue_service::create_for_organizer(&app_state.db_pool, &payload, auth_user.id).await?;
    Ok((StatusCode::CREATED, Json(venue)))
}

pub async fn update_venue_organizer(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
    Extension(auth_user): Extension<AuthenticatedUser>,
    Json(payload): Json<UpdateVenuePayload>,
) -> Result<Json<Venue>, AppError> {
    let venue = venue_service::update_for_organizer(&app_state.db_pool, id, auth_user.id, &payload).await?;
    Ok(Json(venue))
}

pub async fn delete_venue_organizer(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<StatusCode, AppError> {
    venue_service::delete_for_organizer(&app_state.db_pool, id, auth_user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_venues_organizer(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<Venue>>, AppError> {
    let venues = venue_service::list_by_organizer(&app_state.db_pool, auth_user.id).await?;
    Ok(Json(venues))
}


/// GET /api/venues - List all publicly active venues
pub async fn list_venues_public(State(app_state): State<AppState>) -> Result<Json<Vec<Venue>>, AppError> {
    let venues = venue_service::list_all_public(&app_state.db_pool).await?;
    Ok(Json(venues))
}

/// GET /api/venues/:id - Get a single publicly active venue
pub async fn get_venue_by_id_public(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Venue>, AppError> {
    let venue = venue_service::get_by_id_public(&app_state.db_pool, id).await?;
    Ok(Json(venue))
}
