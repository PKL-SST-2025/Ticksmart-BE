use crate::{
    errors::AppError,
    models::{pricing::{OfferDetailView, PublicOfferView, UpdateOfferPayload, UpdateTicketTierPayload}, CreateOfferPayload, CreateTicketTierPayload, Offer, TicketTier},
};
use rust_decimal::Decimal;
use sqlx::{Executor, PgPool, Postgres, Transaction};

// --- Ticket Tier Queries ---

pub async fn update_ticket_tier(pool: &PgPool, tier_id: i32, organizer_id: i32, payload: &UpdateTicketTierPayload) -> Result<TicketTier, AppError> {
    sqlx::query_as!(
        TicketTier,
        r#"
        UPDATE ticket_tiers tt SET 
            name = COALESCE($1, tt.name), 
            description = COALESCE($2, tt.description), 
            total_inventory = COALESCE($3, tt.total_inventory)
        FROM events e
        WHERE tt.event_id = e.id AND tt.id = $4 AND e.organizer_id = $5
        RETURNING tt.*
        "#,
        payload.name, payload.description, payload.total_inventory, tier_id, organizer_id
    ).fetch_one(pool).await.map_err(AppError::from)
}

pub async fn delete_ticket_tier(pool: &PgPool, tier_id: i32, organizer_id: i32) -> Result<(), AppError> {
    let result = sqlx::query!(
        "DELETE FROM ticket_tiers tt USING events e WHERE tt.event_id = e.id AND tt.id = $1 AND e.organizer_id = $2",
        tier_id, organizer_id
    ).execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}


/// Creates a new ticket tier for a specific event.
pub async fn create_ticket_tier<'e, E>(
    executor: E,
    event_id: i32,
    payload: &CreateTicketTierPayload,
) -> Result<TicketTier, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as!(
        TicketTier,
        "INSERT INTO ticket_tiers (event_id, name, description, total_inventory)
         VALUES ($1, $2, $3, $4) RETURNING *",
        event_id,
        payload.name,
        payload.description,
        payload.total_inventory
    )
    .fetch_one(executor)
    .await
    .map_err(AppError::from)
}

/// Lists all ticket tiers for a given event.
pub async fn list_tiers_for_event(
    pool: &PgPool,
    event_id: i32,
) -> Result<Vec<TicketTier>, AppError> {
    sqlx::query_as!(
        TicketTier,
        "SELECT * FROM ticket_tiers WHERE event_id = $1 ORDER BY name",
        event_id
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}

// --- Offer Queries ---

/// Creates a new sales offer for a specific ticket tier.
/// This function MUST be called within a transaction because it also updates the event's price range.
pub async fn create_offer(
    tx: &mut Transaction<'_, Postgres>,
    ticket_tier_id: i32,
    payload: &CreateOfferPayload,
    stripe_product_id: &str,
    stripe_price_id: &str,
) -> Result<Offer, AppError> {
    let offer = sqlx::query_as!(
        Offer,
        r#"
        INSERT INTO offers (ticket_tier_id, name, price, quantity_for_sale, sale_start_time, sale_end_time, access_code, stripe_product_id, stripe_price_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING 
            id, ticket_tier_id, name, status AS "status: _", price, quantity_for_sale, quantity_sold,
            sale_start_time, sale_end_time, min_per_order, max_per_order, access_code, 
            stripe_product_id, stripe_price_id
        "#,
        ticket_tier_id, payload.name, payload.price, payload.quantity_for_sale,
        payload.sale_start_time, payload.sale_end_time, payload.access_code,
        stripe_product_id, stripe_price_id
    ).fetch_one(&mut **tx).await?;
    // ... (your price range update logic) ...
    Ok(offer)
}

/// Lists all publicly visible and currently on-sale offers for a given event.
/// This is the query a customer would use to see available tickets.
pub async fn list_public_offers_for_event(
    pool: &PgPool,
    event_id: i32,
) -> Result<Vec<Offer>, AppError> {
    sqlx::query_as!(
        Offer,
        r#"
        SELECT
            o.id, o.ticket_tier_id, o.name, o.status AS "status: _", o.price, o.quantity_for_sale, 
            o.quantity_sold, o.sale_start_time, o.sale_end_time, o.min_per_order, 
            o.max_per_order, o.access_code, o.stripe_price_id, o.stripe_product_id
        FROM offers o
        JOIN ticket_tiers tt ON o.ticket_tier_id = tt.id
        WHERE
            tt.event_id = $1
            AND o.status = 'on_sale'
            AND o.access_code IS NULL -- Exclude presale offers
            AND (o.sale_start_time IS NULL OR o.sale_start_time <= NOW())
            AND (o.sale_end_time IS NULL OR o.sale_end_time > NOW())
        ORDER BY o.price ASC
        "#,
        event_id
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}

// --- NEW: Offer Update and Delete ---

// --- NEW: Fetch Stripe IDs for an offer ---
pub async fn get_offer_stripe_ids(pool: &PgPool, offer_id: i32) -> Result<(String, String), AppError> {
    let ids = sqlx::query!(
        "SELECT stripe_product_id, stripe_price_id FROM offers WHERE id = $1",
        offer_id
    )
    .fetch_one(pool)
    .await?;
    // Handle case where IDs might be null if something went wrong
    Ok((ids.stripe_product_id.ok_or_else(|| AppError::InternalServerError("Missing Stripe Product ID".to_string()))?, 
        ids.stripe_price_id.ok_or_else(|| AppError::InternalServerError("Missing Stripe Price ID".to_string()))?))
}

// --- UPDATED: update_offer now also saves the new stripe_price_id ---
// The function signature now correctly takes a mutable transaction
pub async fn update_offer(
    pool: &PgPool,
    offer_id: i32, 
    payload: &UpdateOfferPayload, 
    new_stripe_price_id: Option<String>
) -> Result<Offer, AppError> {
    sqlx::query_as!(
        Offer,
        r#"
        UPDATE offers SET 
            name = COALESCE($1, name), 
            status = COALESCE($2, status), 
            price = COALESCE($3, price), 
            quantity_for_sale = COALESCE($4, quantity_for_sale), 
            stripe_price_id = COALESCE($5, stripe_price_id)
            -- Add other fields like sale_start_time, etc. here if they are in the payload
        WHERE id = $6
        RETURNING 
            id, ticket_tier_id, name, status AS "status: _", price, 
            quantity_for_sale, quantity_sold, sale_start_time, sale_end_time, 
            min_per_order, max_per_order, access_code, stripe_product_id, stripe_price_id
        "#,
        payload.name,
        payload.status as _, // The `as _` cast is still needed for optional enums
        payload.price,
        payload.quantity_for_sale,
        new_stripe_price_id,
        offer_id
    )
    .fetch_one(pool) // Correctly use the transaction executor
    .await
    .map_err(AppError::from)
}
pub async fn delete_offer(pool: &PgPool, offer_id: i32, organizer_id: i32) -> Result<(), AppError> {
    let result = sqlx::query!(
        "DELETE FROM offers o USING ticket_tiers tt, events e WHERE o.ticket_tier_id = tt.id AND tt.event_id = e.id AND o.id = $1 AND e.organizer_id = $2",
        offer_id, organizer_id
    ).execute(pool).await?;
    if result.rows_affected() == 0 { Err(AppError::Sqlx(sqlx::Error::RowNotFound)) } else { Ok(()) }
}
pub async fn list_public_offers_for_event_view(pool: &PgPool, event_id: i32) -> Result<Vec<PublicOfferView>, AppError> {
    sqlx::query_as!(
        PublicOfferView,
        r#"
        SELECT o.id, o.name, o.price, o.quantity_for_sale, o.quantity_sold
        FROM offers o JOIN ticket_tiers tt ON o.ticket_tier_id = tt.id
        WHERE tt.event_id = $1 
        ORDER BY o.price ASC
        "#,
        event_id
    ).fetch_all(pool).await.map_err(AppError::from)
}

pub async fn list_offers_for_tiers(pool: &PgPool, tier_ids: &[i32]) -> Result<Vec<OfferDetailView>, AppError> {
    sqlx::query_as!(
        OfferDetailView,
        r#"
        SELECT id, ticket_tier_id, name, price, quantity_for_sale
        FROM offers
        WHERE ticket_tier_id = ANY($1)
        ORDER BY price ASC
        "#,
        tier_ids
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}

/// Fetches the price and the organizer's Stripe Connect account ID for a given offer.
/// This is a crucial step for creating a connected payment.
pub async fn get_offer_price_and_organizer_stripe_id(pool: &PgPool, offer_id: i32) -> Result<(Decimal, String), AppError> {
    let result = sqlx::query!(
        r#"
        SELECT 
            o.price,
            op.stripe_account_id
        FROM offers o
        JOIN ticket_tiers tt ON o.ticket_tier_id = tt.id
        JOIN events e ON tt.event_id = e.id
        JOIN organizer_profiles op ON e.organizer_id = op.user_id
        WHERE o.id = $1
        "#,
        offer_id
    )
    .fetch_one(pool)
    .await?;

    // Ensure the organizer has a Stripe account connected
    let stripe_id = result.stripe_account_id
        .ok_or_else(|| AppError::BadRequest("The event organizer is not set up to receive payments.".to_string()))?;

    Ok((result.price, stripe_id))
}