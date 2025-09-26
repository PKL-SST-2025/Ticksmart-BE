use crate::{
    errors::AppError, models::{organizer_profile::OnboardingPayload, user::OrganizerProfile},
};
use sqlx::{Executor, PgPool, Postgres, Transaction};

/// Fetches an organizer's profile from the database using their user ID.
pub async fn get_profile_by_user_id(
    pool: &PgPool,
    user_id: i32,
) -> Result<OrganizerProfile, AppError> {
    // FIX: Replaced `SELECT *` with an explicit list of all columns
    // The order of columns here MUST match the order of fields in the OrganizerProfile struct.
    sqlx::query_as!(
        OrganizerProfile,
        r#"
        SELECT
            user_id, stripe_account_id, company_name, contact_phone, website_url,
            business_type, tax_id, mcc, representative_first_name, 
            representative_last_name, representative_dob, created_at, last_updated
         FROM organizer_profiles WHERE user_id = $1
        "#,
        user_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}

/// Creates a new organizer profile, linking it to an existing user.
pub async fn create_profile<'e, E>(
    executor: E,
    user_id: i32,
    company_name: Option<String>,
) -> Result<OrganizerProfile, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    // FIX: Replaced `RETURNING *` with an explicit list of all columns
    // to match the OrganizerProfile struct.
    sqlx::query_as!(
        OrganizerProfile,
        "INSERT INTO organizer_profiles (user_id, company_name) VALUES ($1, $2)
         RETURNING
            user_id, stripe_account_id, company_name, contact_phone, website_url,
            business_type, tax_id, mcc, representative_first_name, 
            representative_last_name, representative_dob, created_at, last_updated",
        user_id,
        company_name,
    )
    .fetch_one(executor)
    .await
    .map_err(AppError::from)
}

/// Creates a complete organizer profile for a user.
/// It is generic over the Executor to allow it to be used within a transaction.
pub async fn create_full_profile<'e, E>(
    executor: E,
    user_id: i32,
    payload: &OnboardingPayload,
) -> Result<OrganizerProfile, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as!(
        OrganizerProfile,
        r#"
        INSERT INTO organizer_profiles (
            user_id, company_name, business_type, tax_id, mcc,
            representative_first_name, representative_last_name, representative_dob
            -- Note: We are not inserting address details into our DB,
            -- as they are stored securely on the Stripe Account object.
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING 
            user_id, stripe_account_id, company_name, contact_phone, website_url,
            business_type, tax_id, mcc, representative_first_name, 
            representative_last_name, representative_dob, created_at, last_updated
        "#,
        user_id,
        payload.company.name,
        payload.business_type,
        payload.company.tax_id_number, // This is already an Option, which is correct
        payload.business_profile.mcc,
        payload.representative.first_name,
        payload.representative.last_name,
        payload.representative.dob
    )
    .fetch_one(executor)
    .await
    .map_err(AppError::from)
}

/// Updates an organizer's profile with their new Stripe Connect Account ID.
/// This function does not use `query_as!` so it was already correct.
pub async fn set_stripe_account_id(
    pool: &PgPool,
    user_id: i32,
    stripe_account_id: &str,
) -> Result<(), AppError> {
    let result = sqlx::query!(
        "UPDATE organizer_profiles SET stripe_account_id = $1 WHERE user_id = $2",
        stripe_account_id,
        user_id
    )
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::Sqlx(sqlx::Error::RowNotFound));
    }

    Ok(())
}


/// Finds an organizer's profile by their user_id.
/// The user_id is the primary key and foreign key to the users table.
pub async fn find_by_user_id(pool: &PgPool, user_id: i32) -> Result<Option<OrganizerProfile>, AppError> {
    // --- THIS IS THE FIX ---
    // The SELECT statement now includes all the fields from the OrganizerProfile struct.
    let profile = sqlx::query_as!(
        OrganizerProfile,
        r#"
        SELECT 
            user_id, stripe_account_id, company_name, contact_phone, website_url,
            business_type, tax_id, mcc, representative_first_name, 
            representative_last_name, representative_dob, created_at, last_updated
        FROM organizer_profiles WHERE user_id = $1
        "#,
        user_id
    )
    .fetch_optional(pool)
    .await?;

    Ok(profile)
}



pub async fn get_stripe_account_id_by_user_id(pool: &PgPool, user_id: i32) -> Result<Option<String>, AppError> {
    let record = sqlx::query!(
        "SELECT stripe_account_id FROM organizer_profiles WHERE user_id = $1",
        user_id
    )
    .fetch_one(pool)
    .await?;

    Ok(record.stripe_account_id)
}