use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use validator::Validate;

// Represents a row from the 'venues' table.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Venue {
    pub id: i32,
    pub name: String,
    pub address_line_1: Option<String>,
    pub address_line_2: Option<String>,
    pub city: String,
    pub state: Option<String>,
    pub postal_code: String,
    pub country: String,
    pub capacity: Option<i32>,
    pub latitude: Option<Decimal>,
    pub longitude: Option<Decimal>,
    pub phone_number: Option<String>,
    pub website_url: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
    pub organizer_id: i32,
}


// Payload for creating a new venue.
// --- Payload for CREATING a new venue ---
#[derive(Debug, Deserialize, Validate)]
pub struct CreateVenuePayload {
    #[validate(length(min = 3, max = 255))]
    pub name: String,
    #[validate(length(max = 255))]
    pub address_line_1: Option<String>,
    #[validate(length(max = 100))]
    pub city: String,
    #[validate(length(max = 20))]
    pub postal_code: String,
    #[validate(length(max = 100))]
    pub country: String,
    pub capacity: Option<i32>,
    pub latitude: Option<Decimal>,
    pub longitude: Option<Decimal>,

    
}

// --- Payload for UPDATING an existing venue ---
// All fields are optional, allowing for partial updates (PATCH).
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateVenuePayload {
    #[validate(length(min = 3, max = 255))]
    pub name: Option<String>,
    #[validate(length(max = 255))]
    pub address_line_1: Option<String>,
    #[validate(length(max = 100))]
    pub city: Option<String>,
    #[validate(length(max = 20))]
    pub postal_code: Option<String>,
    #[validate(length(max = 100))]
    pub country: Option<String>,
    pub capacity: Option<i32>,
    pub latitude: Option<Decimal>,
    pub longitude: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AdminUpdateVenuePayload {
    #[validate(length(min = 3, max = 255))]
    pub name: Option<String>,
    #[validate(length(max = 255))]
    pub address_line_1: Option<String>,
    #[validate(length(max = 100))]
    pub city: Option<String>,
    #[validate(length(max = 20))]
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub latitude: Option<Decimal>,
    pub longitude: Option<Decimal>,
    
    pub capacity: Option<i32>,
    pub is_active: Option<bool>,

    // The admin can reassign the venue to a different organizer.
    pub organizer_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AdminCreateVenuePayload {
    #[validate(length(min = 3, max = 255))]
    pub name: String,
    #[validate(length(max = 255))]
    pub address_line_1: Option<String>,
    #[validate(length(max = 100))]
    pub city: String,
    #[validate(length(max = 20))]
    pub postal_code: String,
    #[validate(length(max = 100))]
    pub country: String,
    pub capacity: Option<i32>,
    pub latitude: Option<Decimal>,
    pub longitude: Option<Decimal>,
    
    // The admin MUST specify which organizer owns this new venue.
    pub organizer_id: i32,
}