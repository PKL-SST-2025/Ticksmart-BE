use crate::{
    db::{event_query, organizer_query, pricing_query}, errors::AppError, models::{pricing::{UpdateOfferPayload, UpdateTicketTierPayload}, CreateOfferPayload, CreateTicketTierPayload, Offer, TicketTier}, utils::{stripe_client::StripeClient, validation}
};
use serde_json::Value;
use sqlx::PgPool;
use stripe::{PriceId, ProductId};

// --- Ticket Tier Services ---

/// Service to create a new ticket tier for an event.
pub async fn create_ticket_tier(
    pool: &PgPool,
    event_id: i32,
    organizer_id: i32, // ID of the user making the request
    payload: &CreateTicketTierPayload,
) -> Result<TicketTier, AppError> {
    // 1. Validate the payload.
    validation::validate_payload(payload)?;

    // 2. Authorization: Check if the user is the organizer of the event.
    let event = event_query::get_by_id(pool, event_id).await?;
    if event.organizer_id != organizer_id {
        return Err(AppError::Forbidden(
            "You are not authorized to add tiers to this event.".to_string(),
        ));
    }

    // 3. Call the database query to create the tier.
    pricing_query::create_ticket_tier(pool, event_id, payload).await
}

/// Service to list all ticket tiers for a given event.
pub async fn list_tiers_for_event(pool: &PgPool, event_id: i32) -> Result<Vec<TicketTier>, AppError> {
    pricing_query::list_tiers_for_event(pool, event_id).await
}



pub async fn update_ticket_tier(pool: &PgPool, tier_id: i32, organizer_id: i32, payload: &UpdateTicketTierPayload) -> Result<TicketTier, AppError> {
    validation::validate_payload(payload)?;
    // The query now handles authorization, returning RowNotFound if the organizer doesn't own the tier.
    pricing_query::update_ticket_tier(pool, tier_id, organizer_id, payload).await
}

pub async fn delete_ticket_tier(pool: &PgPool, tier_id: i32, organizer_id: i32) -> Result<(), AppError> {
    pricing_query::delete_ticket_tier(pool, tier_id, organizer_id).await
}


/// Service to list all publicly available offers for an event.
pub async fn list_public_offers_for_event(pool: &PgPool, event_id: i32) -> Result<Vec<Offer>, AppError> {
    pricing_query::list_public_offers_for_event(pool, event_id).await
}



// --- Offer Services ---

/// Service to create a new sales offer.
pub async fn create_offer(
    pool: &PgPool,
    stripe_client: &StripeClient,
    ticket_tier_id: i32,
    organizer_id: i32,
    payload: &CreateOfferPayload,
) -> Result<Offer, AppError> {
    validation::validate_payload(payload)?;
    
    let (event_title, stripe_connect_id) = authorize_and_get_stripe_id_for_tier(pool, ticket_tier_id, organizer_id).await?;
    
    let product_name = format!("{} - {}", event_title, payload.name);
    let (stripe_product, stripe_price) = stripe_client
        .create_product_and_price(&stripe_connect_id, &product_name, payload.price, "usd")
        .await?;

    let mut tx = pool.begin().await?;
    let offer_result = pricing_query::create_offer(
        &mut tx, ticket_tier_id, payload, &stripe_product.id.to_string(), &stripe_price.id.to_string()
    ).await;
    
    match offer_result {
        Ok(offer) => { tx.commit().await?; Ok(offer) },
        Err(e) => { tx.rollback().await?; Err(e) }
    }
}

/// Service to update an existing sales offer.
pub async fn update_offer(pool: &PgPool, stripe_client: &StripeClient, offer_id: i32, organizer_id: i32, payload: &UpdateOfferPayload) -> Result<Offer, AppError> {
    validation::validate_payload(payload)?;
    
    let organizer_stripe_id = authorize_and_get_stripe_id_for_offer(pool, offer_id, organizer_id).await?;
    let (product_id_str, old_price_id_str) = pricing_query::get_offer_stripe_ids(pool, offer_id).await?;

    let mut tx = pool.begin().await?;
    let mut new_price_id: Option<String> = None;

    if let Some(new_price) = payload.price {
        // --- THIS IS THE FIX ---
        // We no longer parse into ProductId/PriceId. We pass the strings directly.
        let updated_price_json: Value = stripe_client
            .update_product_and_price(
                &organizer_stripe_id,
                &product_id_str,
                &old_price_id_str,
                payload.name.as_deref().unwrap_or(""),
                new_price,
                "IDR" // Or another currency
            )
            .await?;
        
        // Access the `id` field from the returned JSON Value
        new_price_id = updated_price_json
            .get("id")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
    }

    let offer_result = pricing_query::update_offer( pool, offer_id, payload, new_price_id).await;
    
    match offer_result {
        Ok(offer) => { tx.commit().await?; Ok(offer) },
        Err(e) => { tx.rollback().await?; Err(e) }
    }
}

/// Service to delete an existing sales offer.
pub async fn delete_offer(pool: &PgPool, stripe_client: &StripeClient, offer_id: i32, organizer_id: i32) -> Result<(), AppError> {
    let organizer_stripe_id = authorize_and_get_stripe_id_for_offer(pool, offer_id, organizer_id).await?;
    let (product_id_str, _) = pricing_query::get_offer_stripe_ids(pool, offer_id).await?;
    let product_id = product_id_str.parse::<ProductId>().unwrap();

    // Archive the product on Stripe
    stripe_client.archive_product(&organizer_stripe_id, &product_id).await?;

    // Delete the offer from our database
    pricing_query::delete_offer(pool, offer_id, organizer_id).await
}


// --- Private Helper Functions for Authorization ---

// --- THIS IS THE MISSING HELPER FUNCTION ---
/// Checks if an organizer owns the event associated with an OFFER and returns their Stripe ID.
async fn authorize_and_get_stripe_id_for_offer(pool: &PgPool, offer_id: i32, organizer_id: i32) -> Result<String, AppError> {
    let result: Option<(i32, Option<String>)> = sqlx::query_as(
        "SELECT e.organizer_id, op.stripe_account_id FROM events e 
         JOIN ticket_tiers tt ON e.id = tt.event_id 
         JOIN offers o ON tt.id = o.ticket_tier_id 
         JOIN organizer_profiles op ON e.organizer_id = op.user_id
         WHERE o.id = $1"
    ).bind(offer_id).fetch_optional(pool).await?;
    
    let (event_organizer_id, stripe_id_opt) = result.ok_or_else(|| AppError::Sqlx(sqlx::Error::RowNotFound))?;
    
    if event_organizer_id != organizer_id {
        return Err(AppError::Forbidden("You are not authorized to modify this offer.".to_string()));
    }
    
    stripe_id_opt.ok_or_else(|| AppError::BadRequest("Organizer has not connected their Stripe account.".to_string()))
}

/// Checks if an organizer owns the event associated with a TIER and returns their Stripe ID and the event title.
async fn authorize_and_get_stripe_id_for_tier(pool: &PgPool, tier_id: i32, organizer_id: i32) -> Result<(String, String), AppError> {
    let result: Option<(i32, Option<String>, String)> = sqlx::query_as(
        "SELECT e.organizer_id, op.stripe_account_id, e.title FROM events e 
         JOIN ticket_tiers tt ON e.id = tt.event_id 
         JOIN organizer_profiles op ON e.organizer_id = op.user_id
         WHERE tt.id = $1"
    ).bind(tier_id).fetch_optional(pool).await?;
    
    let (event_organizer_id, stripe_id_opt, event_title) = result.ok_or_else(|| AppError::Sqlx(sqlx::Error::RowNotFound))?;
    
    if event_organizer_id != organizer_id {
        return Err(AppError::Forbidden("You are not authorized to modify this tier.".to_string()));
    }
    
    let stripe_id = stripe_id_opt.ok_or_else(|| AppError::BadRequest("Organizer has not connected their Stripe account.".to_string()))?;

    Ok((event_title, stripe_id))
}