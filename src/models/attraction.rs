use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use validator::Validate;


#[derive(Debug, Serialize, Deserialize, sqlx::Type, Clone, Copy, Default)]
#[sqlx(type_name = "attraction_type", rename_all = "snake_case")]
pub enum AttractionType {
    #[default]
    Music,
    Speaker,
    Comedy,
    SpecialGuest,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Attraction {
    pub id: i32,
    pub organizer_id: Option<i32>, // The owner of the attraction
    pub name: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    #[sqlx(rename = "type")]
    pub kind: AttractionType,
    pub created_at: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
}
// Payload for an ORGANIZER creating a new attraction
#[derive(Debug, Deserialize, Validate)]
pub struct CreateAttractionPayload {
    #[validate(length(min = 2, max = 255))]
    pub name: String,
    pub kind: AttractionType,
    pub description: Option<String>,
    #[validate(url)]
    pub image_url: Option<String>,
}

// --- NEW: Payload for UPDATING an attraction ---
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateAttractionPayload {
    #[validate(length(min = 2, max = 255))]
    pub name: Option<String>,
    pub kind: Option<AttractionType>,
    pub description: Option<String>,
    #[validate(url)]
    pub image_url: Option<String>,
}

// Payload for assigning an attraction to an event (from your original code)
#[derive(Debug, Deserialize)]
pub struct AssignAttractionPayload {
    pub attraction_id: i32,
    pub performance_time: Option<DateTime<Utc>>,
    pub stage_name: Option<String>,
}


// Payload for an ADMIN updating an attraction (can reassign owner)
#[derive(Debug, Deserialize, Validate)]
pub struct AdminUpdateAttractionPayload {
    #[validate(length(min = 2, max = 255))]
    pub name: Option<String>,
    pub kind: Option<AttractionType>,
    pub description: Option<String>,
    #[validate(url)]
    pub image_url: Option<String>,
    pub organizer_id: Option<i32>, // Admin can change the owner
}

// --- THIS IS THE NEW PAYLOAD for an ADMIN creating an attraction ---
#[derive(Debug, Deserialize, Validate)]
pub struct AdminCreateAttractionPayload {
    #[validate(length(min = 2, max = 255))]
    pub name: String,
    pub kind: AttractionType,
    pub description: Option<String>,
    #[validate(url)]
    pub image_url: Option<String>,
    
    // The admin MUST specify which organizer owns this new attraction.
    pub organizer_id: i32,
}
