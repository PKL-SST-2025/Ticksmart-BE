use crate::{
    errors::AppError,
    models::{venue::{AdminCreateVenuePayload, AdminUpdateVenuePayload, UpdateVenuePayload}, CreateVenuePayload, Venue},
};
use sqlx::{PgPool, Executor, Postgres};


/// Fetches a single venue by its ID. Returns a RowNotFound error if not found.
pub async fn get_by_id(pool: &PgPool, id: i32) -> Result<Venue, AppError> {
    sqlx::query_as!(Venue, "SELECT * FROM venues WHERE id = $1", id)
        .fetch_one(pool)
        .await
        .map_err(AppError::from)
}

/// Updates an existing venue.
/// Note: This uses a dynamic query builder for partial updates.
pub async fn update(pool: &PgPool, id: i32, payload: &UpdateVenuePayload) -> Result<Venue, AppError> {
    sqlx::query_as!(
        Venue,
        r#"
        UPDATE venues
        SET 
            name = COALESCE($1, name),
            address_line_1 = COALESCE($2, address_line_1),
            city = COALESCE($3, city),
            postal_code = COALESCE($4, postal_code),
            country = COALESCE($5, country),
            capacity = COALESCE($6, capacity),
            latitude = COALESCE($7, latitude),
            longitude = COALESCE($8, longitude),
            is_active = COALESCE($9, is_active)
        WHERE id = $10
        RETURNING *
        "#,
        payload.name,
        payload.address_line_1,
        payload.city,
        payload.postal_code,
        payload.country,
        payload.capacity,
        payload.latitude,
        payload.longitude,
        payload.is_active,
        id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}

/// Deletes a venue by its ID.
pub async fn delete(pool: &PgPool, id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM venues WHERE id = $1", id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        Err(AppError::Conflict("Venue not found".to_string()))
    } else {
        Ok(())
    }
}

/// Lists all active venues.
pub async fn list_all(pool: &PgPool) -> Result<Vec<Venue>, AppError> {
    sqlx::query_as!(Venue, "SELECT * FROM venues WHERE is_active = true ORDER BY name")
        .fetch_all(pool)
        .await
        .map_err(AppError::from)
}

/// Creates a new venue for a specific organizer.
pub async fn create(pool: &PgPool, payload: &CreateVenuePayload, organizer_id: i32) -> Result<Venue, AppError> {
    sqlx::query_as!(
        Venue,
        r#"
        INSERT INTO venues (name, address_line_1, city, postal_code, country, capacity, latitude, longitude, organizer_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *
        "#,
        payload.name, payload.address_line_1, payload.city, payload.postal_code,
        payload.country, payload.capacity, payload.latitude, payload.longitude,
        organizer_id // The owner's ID is now inserted
    )
    .fetch_one(pool)
    .await.map_err(AppError::from)
}

/// Fetches a single venue by its ID, but ONLY if it belongs to the specified organizer.
pub async fn get_by_id_for_organizer(pool: &PgPool, id: i32, organizer_id: i32) -> Result<Venue, AppError> {
    sqlx::query_as!(Venue, "SELECT * FROM venues WHERE id = $1 AND organizer_id = $2", id, organizer_id)
        .fetch_one(pool).await.map_err(AppError::from)
}

/// Updates a venue, but ONLY if it belongs to the specified organizer.
pub async fn update_for_organizer(pool: &PgPool, id: i32, organizer_id: i32, payload: &UpdateVenuePayload) -> Result<Venue, AppError> {
    sqlx::query_as!(
        Venue,
        r#"
        UPDATE venues SET 
            name = COALESCE($1, name),
            address_line_1 = COALESCE($2, address_line_1),
            city = COALESCE($3, city),
            postal_code = COALESCE($4, postal_code),
            country = COALESCE($5, country),
            capacity = COALESCE($6, capacity),
            latitude = COALESCE($7, latitude),
            longitude = COALESCE($8, longitude),
            is_active = COALESCE($9, is_active)
        WHERE id = $10 AND organizer_id = $11
        RETURNING *
        "#,
        payload.name,
        payload.address_line_1,
        payload.city,
        payload.postal_code,
        payload.country,
        payload.capacity,
        payload.latitude,
        payload.longitude,
        payload.is_active,
        id,
        organizer_id
    ).fetch_one(pool).await.map_err(AppError::from)
}

/// Deletes a venue, but ONLY if it belongs to the specified organizer.
pub async fn delete_for_organizer(pool: &PgPool, id: i32, organizer_id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM venues WHERE id = $1 AND organizer_id = $2", id, organizer_id)
        .execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}

/// Lists all active venues for a specific organizer.
pub async fn list_by_organizer(pool: &PgPool, organizer_id: i32) -> Result<Vec<Venue>, AppError> {
    sqlx::query_as!(Venue, "SELECT * FROM venues WHERE is_active = true AND organizer_id = $1 ORDER BY name", organizer_id)
        .fetch_all(pool).await.map_err(AppError::from)
}

pub async fn create_by_admin(pool: &PgPool, payload: &AdminCreateVenuePayload) -> Result<Venue, AppError> {
    sqlx::query_as!(
        Venue,
        r#"
        INSERT INTO venues (name, address_line_1, city, postal_code, country, capacity, latitude, longitude, organizer_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *
        "#,
        payload.name, payload.address_line_1, payload.city, payload.postal_code,
        payload.country, payload.capacity, payload.latitude, payload.longitude,
        payload.organizer_id // Use the ID from the payload
    )
    .fetch_one(pool)
    .await.map_err(AppError::from)
}

// --- THIS IS THE NEW "UPDATE" QUERY for Admins ---
pub async fn update_by_admin(pool: &PgPool, id: i32, payload: &AdminUpdateVenuePayload) -> Result<Venue, AppError> {
    sqlx::query_as!(
        Venue,
        r#"
        UPDATE venues
        SET 
            name = COALESCE($1, name),
            -- ... other COALESCE fields for address, city, etc. ...
            capacity = COALESCE($2, capacity),
            is_active = COALESCE($3, is_active),
            organizer_id = COALESCE($4, organizer_id) -- Allow reassigning the owner
        WHERE id = $5
        RETURNING *
        "#,
        payload.name,
        payload.capacity,
        payload.is_active,
        payload.organizer_id,
        id
    ).fetch_one(pool).await.map_err(AppError::from)
}

// --- These admin-level queries do not need an organizer_id check ---
pub async fn get_by_id_admin(pool: &PgPool, id: i32) -> Result<Venue, AppError> {
    sqlx::query_as!(Venue, "SELECT * FROM venues WHERE id = $1", id)
        .fetch_one(pool).await.map_err(AppError::from)
}
pub async fn delete_admin(pool: &PgPool, id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM venues WHERE id = $1", id).execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}
pub async fn list_all_admin(pool: &PgPool) -> Result<Vec<Venue>, AppError> {
    sqlx::query_as!(Venue, "SELECT * FROM venues ORDER BY name")
        .fetch_all(pool).await.map_err(AppError::from)
}

// --- NEW: Public-facing query to list all ACTIVE venues ---
pub async fn list_all_public(pool: &PgPool) -> Result<Vec<Venue>, AppError> {
    sqlx::query_as!(
        Venue,
        // The key is the `WHERE is_active = true` clause
        "SELECT * FROM venues WHERE is_active = true ORDER BY name"
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}

// --- NEW: Public-facing query to get a single ACTIVE venue by ID ---
pub async fn get_by_id_public(pool: &PgPool, id: i32) -> Result<Venue, AppError> {
    sqlx::query_as!(
        Venue,
        // This also checks that the venue is active before returning it
        "SELECT * FROM venues WHERE id = $1 AND is_active = true",
        id
    )
    .fetch_one(pool) // Will correctly return RowNotFound if the venue is inactive or doesn't exist
    .await
    .map_err(AppError::from)
}