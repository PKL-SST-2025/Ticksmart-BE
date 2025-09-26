use std::collections::HashMap;

use crate::{
    db::{event_query, pricing_query},
    errors::AppError,
    models::{pricing::{OfferDetailView, TierWithOffersView}, response::EventDetailResponse, CreateEventPayload, Event, UpdateEventPayload},
    utils::validation,
};
use sqlx::PgPool;

/// Service to create a new event.
/// The `organizer_id` is passed in from the authenticated user's token claims.
pub async fn create(
    pool: &PgPool,
    payload: &CreateEventPayload,
    organizer_id: i32,
) -> Result<Event, AppError> {
    // 1. Validate the incoming payload.
    validation::validate_payload(payload)?;

    // 2. Call the database query to create the event.
    event_query::create(pool, payload, organizer_id).await
}

/// Service to fetch a single event by its ID. (Simple pass-through)
pub async fn get_by_id(pool: &PgPool, id: i32) -> Result<Event, AppError> {
    event_query::get_by_id(pool, id).await
}


/// Fetches and assembles all the data needed for the public event detail page.
pub async fn get_public_event_detail(pool: &PgPool, id: i32) -> Result<EventDetailResponse, AppError> {
    // 1. Fetch the main event details.
    let event = event_query::get_public_detail_by_id(pool, id).await?;

    // --- THIS IS THE REWRITTEN LOGIC ---

    // 2. Fetch the raw `TicketTier` data from the database.
    let raw_tiers = pricing_query::list_tiers_for_event(pool, id).await?;
    
    let mut tiers_with_offers: Vec<TierWithOffersView> = Vec::new();

    // 3. If there are any tiers, fetch all their associated offers.
    if !raw_tiers.is_empty() {
        let tier_ids: Vec<i32> = raw_tiers.iter().map(|t| t.id).collect();
        let offers = pricing_query::list_offers_for_tiers(pool, &tier_ids).await?;
        
        // 4. Group the offers by their parent tier_id for efficient lookup.
        let mut offers_by_tier: HashMap<i32, Vec<OfferDetailView>> = HashMap::new();
        for offer in offers {
            offers_by_tier.entry(offer.ticket_tier_id).or_default().push(offer);
        }

        // 5. Manually transform the raw_tiers into the TierWithOffersView struct.
        for raw_tier in raw_tiers {
            tiers_with_offers.push(TierWithOffersView {
                id: raw_tier.id,
                name: raw_tier.name,
                description: raw_tier.description,
                total_inventory: raw_tier.total_inventory,
                // Get the offers for this tier from our HashMap, or an empty vec if none exist.
                offers: offers_by_tier.remove(&raw_tier.id).unwrap_or_default(),
            });
        }
    }

    Ok(EventDetailResponse { event, tiers: tiers_with_offers })
}

/// Service to list all published, upcoming events. (Simple pass-through)
pub async fn list_published(pool: &PgPool) -> Result<Vec<Event>, AppError> {
    event_query::list_published(pool).await
}

/// Service to update an event.
/// Contains critical business logic for authorization.
pub async fn update(
    pool: &PgPool,
    event_id: i32,
    organizer_id: i32, // The ID of the user attempting the update.
    payload: &UpdateEventPayload,
) -> Result<Event, AppError> {
    // 1. Validate the payload.
    validation::validate_payload(payload)?;

    // 2. Authorization: Fetch the event first to ensure the user is the owner.
    let event = event_query::get_by_id(pool, event_id).await?;
    if event.organizer_id != organizer_id {
        return Err(AppError::Forbidden(
            "You are not authorized to modify this event.".to_string(),
        ));
    }

    // 3. If authorized, proceed with the update.
    event_query::update(pool, event_id, payload).await
}

/// Service to list all events for a specific organizer.
pub async fn list_by_organizer(pool: &PgPool, organizer_id: i32) -> Result<Vec<Event>, AppError> {
    event_query::list_by_organizer(pool, organizer_id).await
}

/// Service to delete an event.
/// Also contains the same critical authorization logic.
pub async fn delete(pool: &PgPool, event_id: i32, organizer_id: i32) -> Result<(), AppError> {
    // 1. Authorization: Fetch the event to check ownership.
    let event = event_query::get_by_id(pool, event_id).await?;
    if event.organizer_id != organizer_id {
        return Err(AppError::Forbidden(
            "You are not authorized to delete this event.".to_string(),
        ));
    }

    // 2. If authorized, proceed with the deletion.
    event_query::delete(pool, event_id).await
}

