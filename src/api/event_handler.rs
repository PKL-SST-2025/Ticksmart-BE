use crate::{
    errors::AppError,
    models::{auth::AuthenticatedUser, response::EventDetailResponse, CreateEventPayload, Event, UpdateEventPayload},
    service::event_service,
    AppState,
};
use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    Json,
};

/// Handler to create a new event.
/// The `organizer_id` is extracted from the JWT token by the auth middleware.
pub async fn create_event(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>, // Authenticated user
    Json(payload): Json<CreateEventPayload>,
) -> Result<(StatusCode, Json<Event>), AppError> {
    // Pass the organizer's ID from the token to the service for creation and ownership assignment.
    let event = event_service::create(&app_state.db_pool, &payload, auth_user.id).await?;
    Ok((StatusCode::CREATED, Json(event)))
}

/// GET /api/events/:id - Get a single event (public)
pub async fn get_event_by_id(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<EventDetailResponse>, AppError> {
    let event_detail = event_service::get_public_event_detail(&app_state.db_pool, id).await?;
    Ok(Json(event_detail))
}

/// GET /api/events - List all published events (public)
pub async fn list_published_events(
    State(app_state): State<AppState>,
) -> Result<Json<Vec<Event>>, AppError> {
    let events = event_service::list_published(&app_state.db_pool).await?;
    Ok(Json(events))
}

/// GET /api/organizer/events - List all events for the current organizer
pub async fn list_organizer_events(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<Event>>, AppError> {
    let events = event_service::list_by_organizer(&app_state.db_pool, auth_user.id).await?;
    Ok(Json(events))
}

/// PATCH /api/events/:id - Update an event (organizer-only, with ownership check)
pub async fn update_event(
    State(app_state): State<AppState>,
    Path(event_id): Path<i32>,
    Extension(auth_user): Extension<AuthenticatedUser>,
    Json(payload): Json<UpdateEventPayload>,
) -> Result<Json<Event>, AppError> {
    let updated_event =
        event_service::update(&app_state.db_pool, event_id, auth_user.id, &payload).await?;
    Ok(Json(updated_event))
}

/// DELETE /api/events/:id - Delete an event (organizer-only, with ownership check)
pub async fn delete_event(
    State(app_state): State<AppState>,
    Path(event_id): Path<i32>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<StatusCode, AppError> {
    event_service::delete(&app_state.db_pool, event_id, auth_user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}


