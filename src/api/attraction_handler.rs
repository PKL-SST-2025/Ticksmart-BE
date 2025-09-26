use crate::{
    errors::AppError,
    models::{attraction::{AdminCreateAttractionPayload, AdminUpdateAttractionPayload, AssignAttractionPayload}, auth::AuthenticatedUser, Attraction, AttractionType, CreateAttractionPayload, UpdateAttractionPayload},
    service::attraction_service,
    AppState,
};
use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    Json,
};


/// Handler for an organizer to add an attraction to their event's lineup.
/// POST /api/events/:event_id/attractions
#[tracing::instrument(skip(app_state, payload))]
pub async fn add_attraction_to_event(
    State(app_state): State<AppState>,
    Path(event_id): Path<i32>,
    Extension(organizer_id): Extension<i32>,
    Json(payload): Json<AssignAttractionPayload>,
) -> Result<StatusCode, AppError> {
    attraction_service::add_to_event(&app_state.db_pool, event_id, organizer_id, &payload).await?;
    Ok(StatusCode::CREATED)
}

/// Handler for an organizer to remove an attraction from their event's lineup.
/// DELETE /api/events/:event_id/attractions/:attraction_id
#[tracing::instrument(skip(app_state))]
pub async fn remove_attraction_from_event(
    State(app_state): State<AppState>,
    Path((event_id, attraction_id)): Path<(i32, i32)>,
    Extension(organizer_id): Extension<i32>,
) -> Result<StatusCode, AppError> {
    attraction_service::remove_from_event(&app_state.db_pool, event_id, attraction_id, organizer_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Public Handlers ---
pub async fn list_attractions_public(State(app_state): State<AppState>) -> Result<Json<Vec<Attraction>>, AppError> {
    let attractions = attraction_service::list_all_public(&app_state.db_pool).await?;
    Ok(Json(attractions))
}
pub async fn get_attraction_by_id_public(State(app_state): State<AppState>, Path(id): Path<i32>) -> Result<Json<Attraction>, AppError> {
    let attraction = attraction_service::get_by_id_public(&app_state.db_pool, id).await?;
    Ok(Json(attraction))
}


// --- Organizer Handlers ---
pub async fn create_attraction_organizer(State(app_state): State<AppState>, Extension(auth_user): Extension<AuthenticatedUser>, Json(payload): Json<CreateAttractionPayload>) -> Result<(StatusCode, Json<Attraction>), AppError> {
    let attraction = attraction_service::create_for_organizer(&app_state.db_pool, &payload, auth_user.id).await?;
    Ok((StatusCode::CREATED, Json(attraction)))
}
pub async fn list_attractions_organizer(State(app_state): State<AppState>, Extension(auth_user): Extension<AuthenticatedUser>) -> Result<Json<Vec<Attraction>>, AppError> {
    let attractions = attraction_service::list_by_organizer(&app_state.db_pool, auth_user.id).await?;
    Ok(Json(attractions))
}
pub async fn update_attraction_organizer(State(app_state): State<AppState>, Path(id): Path<i32>, Extension(auth_user): Extension<AuthenticatedUser>, Json(payload): Json<UpdateAttractionPayload>) -> Result<Json<Attraction>, AppError> {
    let attraction = attraction_service::update_for_organizer(&app_state.db_pool, id, auth_user.id, &payload).await?;
    Ok(Json(attraction))
}
pub async fn delete_attraction_organizer(State(app_state): State<AppState>, Path(id): Path<i32>, Extension(auth_user): Extension<AuthenticatedUser>) -> Result<StatusCode, AppError> {
    attraction_service::delete_for_organizer(&app_state.db_pool, id, auth_user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- NEW: Admin Handlers ---
pub async fn create_attraction_admin(
    State(app_state): State<AppState>,
    Json(payload): Json<AdminCreateAttractionPayload>,
) -> Result<(StatusCode, Json<Attraction>), AppError> {
    let attraction = attraction_service::create_by_admin(&app_state.db_pool, &payload).await?;
    Ok((StatusCode::CREATED, Json(attraction)))
}



pub async fn delete_attraction_admin(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<StatusCode, AppError> {
    attraction_service::delete_by_admin(&app_state.db_pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_attraction_admin(State(app_state): State<AppState>, Path(id): Path<i32>, Json(payload): Json<AdminUpdateAttractionPayload>) -> Result<Json<Attraction>, AppError> {
    let attraction = attraction_service::update_by_admin(&app_state.db_pool, id, &payload).await?;
    Ok(Json(attraction))
}