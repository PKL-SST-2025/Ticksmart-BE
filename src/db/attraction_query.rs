use crate::{
    errors::AppError,
    models::{attraction::{AdminCreateAttractionPayload, AdminUpdateAttractionPayload, AssignAttractionPayload, CreateAttractionPayload, UpdateAttractionPayload}, Attraction, AttractionType},
};
use chrono::{DateTime, Utc};
use sqlx::{Executor, PgPool, Postgres};

/// Creates a new attraction.

// --- Organizer-specific Queries ---
pub async fn create_for_organizer(pool: &PgPool, payload: &CreateAttractionPayload, organizer_id: i32) -> Result<Attraction, AppError> {
    sqlx::query_as!(
        Attraction,
        r#"
        INSERT INTO attractions (name, "type", description, image_url, organizer_id) VALUES ($1, $2, $3, $4, $5)
        RETURNING id, organizer_id, name, description, image_url, "type" AS "kind: _", created_at, last_updated
        "#,
        payload.name, payload.kind as _, payload.description, payload.image_url, organizer_id
    ).fetch_one(pool).await.map_err(AppError::from)
}

pub async fn update_for_organizer(pool: &PgPool, id: i32, organizer_id: i32, payload: &UpdateAttractionPayload) -> Result<Attraction, AppError> {
    sqlx::query_as!(
        Attraction,
        r#"
        UPDATE attractions SET name = COALESCE($1, name), "type" = COALESCE($2, "type"), description = COALESCE($3, description), image_url = COALESCE($4, image_url)
        WHERE id = $5 AND organizer_id = $6
        RETURNING id, organizer_id, name, description, image_url, "type" AS "kind: _", created_at, last_updated
        "#,
        payload.name, payload.kind as _, payload.description, payload.image_url, id, organizer_id
    ).fetch_one(pool).await.map_err(AppError::from)
}

pub async fn delete_for_organizer(pool: &PgPool, id: i32, organizer_id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM attractions WHERE id = $1 AND organizer_id = $2", id, organizer_id).execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}

pub async fn list_by_organizer(pool: &PgPool, organizer_id: i32) -> Result<Vec<Attraction>, AppError> {
    sqlx::query_as!(
        Attraction,
        r#"SELECT id, organizer_id, name, description, image_url, "type" AS "kind: _", created_at, last_updated FROM attractions WHERE organizer_id = $1 ORDER BY name"#,
        organizer_id
    ).fetch_all(pool).await.map_err(AppError::from)
}


/// Assigns an attraction to a specific event in the join table.
pub async fn add_to_event(
    pool: &PgPool,
    event_id: i32,
    payload: &AssignAttractionPayload,
) -> Result<(), AppError> {
    sqlx::query!(
        "INSERT INTO event_attractions (event_id, attraction_id, performance_time, stage_name)
         VALUES ($1, $2, $3, $4)",
        event_id,
        payload.attraction_id,
        payload.performance_time,
        payload.stage_name
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Removes an attraction from an event.
pub async fn remove_from_event(pool: &PgPool, event_id: i32, attraction_id: i32) -> Result<(), AppError> {
    let result = sqlx::query!(
        "DELETE FROM event_attractions WHERE event_id = $1 AND attraction_id = $2",
        event_id,
        attraction_id
    )
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        Err(AppError::Sqlx(sqlx::Error::RowNotFound))
    } else {
        Ok(())
    }
}

// --- Public Queries ---
pub async fn list_all_public(pool: &PgPool) -> Result<Vec<Attraction>, AppError> {
    sqlx::query_as!(Attraction, r#"SELECT id, organizer_id, name, description, image_url, "type" AS "kind: _", created_at, last_updated FROM attractions ORDER BY name"#)
        .fetch_all(pool).await.map_err(AppError::from)
}
pub async fn get_by_id_public(pool: &PgPool, id: i32) -> Result<Attraction, AppError> {
    sqlx::query_as!(Attraction, r#"SELECT id, organizer_id, name, description, image_url, "type" AS "kind: _", created_at, last_updated FROM attractions WHERE id = $1"#, id)
        .fetch_one(pool).await.map_err(AppError::from)
}



// --- NEW: Admin-specific Queries ---

/// Creates a new attraction by an admin on behalf of an organizer.
pub async fn create_by_admin(pool: &PgPool, payload: &AdminCreateAttractionPayload) -> Result<Attraction, AppError> {
    sqlx::query_as!(
        Attraction,
        r#"
        INSERT INTO attractions (name, "type", description, image_url, organizer_id) VALUES ($1, $2, $3, $4, $5)
        RETURNING id, organizer_id, name, description, image_url, "type" AS "kind: _", created_at, last_updated
        "#,
        payload.name, payload.kind as _, payload.description, payload.image_url, payload.organizer_id
    ).fetch_one(pool).await.map_err(AppError::from)
}

/// Updates an existing attraction by an admin. Can change any field, including the owner.
pub async fn update_by_admin(pool: &PgPool, id: i32, payload: &AdminUpdateAttractionPayload) -> Result<Attraction, AppError> {
    sqlx::query_as!(
        Attraction,
        r#"
        UPDATE attractions SET 
            name = COALESCE($1, name), "type" = COALESCE($2, "type"), description = COALESCE($3, description), 
            image_url = COALESCE($4, image_url), organizer_id = COALESCE($5, organizer_id)
        WHERE id = $6
        RETURNING id, organizer_id, name, description, image_url, "type" AS "kind: _", created_at, last_updated
        "#,
        payload.name, payload.kind as _, payload.description, payload.image_url, payload.organizer_id, id
    ).fetch_one(pool).await.map_err(AppError::from)
}

/// Deletes an attraction by its ID, without an ownership check.
pub async fn delete_by_admin(pool: &PgPool, id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM attractions WHERE id = $1", id).execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}

