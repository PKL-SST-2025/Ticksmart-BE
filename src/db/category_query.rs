use crate::{
    errors::AppError,
    models::{Genre, Segment, SubGenre},
};
use sqlx::{PgPool};

// --- Segment Queries ---

pub async fn create_segment(pool: &PgPool, name: &str) -> Result<Segment, AppError> {
    sqlx::query_as!(Segment, "INSERT INTO segments (name) VALUES ($1) RETURNING *", name)
        .fetch_one(pool)
        .await
        .map_err(AppError::from)
}

pub async fn list_segments(pool: &PgPool) -> Result<Vec<Segment>, AppError> {
    sqlx::query_as!(Segment, "SELECT * FROM segments ORDER BY name")
        .fetch_all(pool)
        .await
        .map_err(AppError::from)
}

// --- Genre Queries ---

pub async fn create_genre(pool: &PgPool, name: &str, segment_id: i32) -> Result<Genre, AppError> {
    sqlx::query_as!(
        Genre,
        "INSERT INTO genres (name, segment_id) VALUES ($1, $2) RETURNING *",
        name,
        segment_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}

pub async fn list_genres_by_segment(
    pool: &PgPool,
    segment_id: i32,
) -> Result<Vec<Genre>, AppError> {
    sqlx::query_as!(
        Genre,
        "SELECT * FROM genres WHERE segment_id = $1 ORDER BY name",
        segment_id
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}

// --- Sub-Genre Queries ---

pub async fn create_sub_genre(
    pool: &PgPool,
    name: &str,
    genre_id: i32,
) -> Result<SubGenre, AppError> {
    sqlx::query_as!(
        SubGenre,
        "INSERT INTO sub_genres (name, genre_id) VALUES ($1, $2) RETURNING *",
        name,
        genre_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}

pub async fn list_sub_genres_by_genre(
    pool: &PgPool,
    genre_id: i32,
) -> Result<Vec<SubGenre>, AppError> {
    sqlx::query_as!(
        SubGenre,
        "SELECT * FROM sub_genres WHERE genre_id = $1 ORDER BY name",
        genre_id
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}


pub async fn update_segment(pool: &PgPool, id: i32, name: &str) -> Result<Segment, AppError> {
    sqlx::query_as!(Segment, "UPDATE segments SET name = $1 WHERE id = $2 RETURNING *", name, id)
        .fetch_one(pool).await.map_err(AppError::from)
}

pub async fn delete_segment(pool: &PgPool, id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM segments WHERE id = $1", id).execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}


// --- Genre Queries ---
pub async fn update_genre(pool: &PgPool, id: i32, name: &str) -> Result<Genre, AppError> {
    sqlx::query_as!(Genre, "UPDATE genres SET name = $1 WHERE id = $2 RETURNING *", name, id)
        .fetch_one(pool).await.map_err(AppError::from)
}

pub async fn delete_genre(pool: &PgPool, id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM genres WHERE id = $1", id).execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}




// --- Sub-Genre Queries ---
pub async fn update_sub_genre(pool: &PgPool, id: i32, name: &str) -> Result<SubGenre, AppError> {
    sqlx::query_as!(SubGenre, "UPDATE sub_genres SET name = $1 WHERE id = $2 RETURNING *", name, id)
        .fetch_one(pool).await.map_err(AppError::from)
}

pub async fn delete_sub_genre(pool: &PgPool, id: i32) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM sub_genres WHERE id = $1", id).execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}