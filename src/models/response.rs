// src/models/responses.rs

use serde::Serialize;
// Import your existing database models.
// The paths might be slightly different depending on your project structure.
use crate::models::{
    admin::{Admin, AdminResponse}, event::PublicEventDetailView, pricing::{PublicOfferView, TierWithOffersView}, user::{OrganizerProfile, User, UserRole}, Event
};


/// A struct that combines a base User with their OrganizerProfile data.
#[derive(Serialize, Debug)]
pub struct OrganizerResponse {
    // `serde(flatten)` merges the fields of the User struct (id, email, username)
    // directly into this response, so you don't get a nested object.
    #[serde(flatten)]
    pub user: User,

    #[serde(flatten)]
    pub profile: OrganizerProfile,
}

/// The primary response enum for the `/me` endpoint.
/// This structure ensures the frontend always knows what kind of user they are dealing with.
/// `serde(tag = "role", content = "data")` will produce JSON like:
/// `{ "role": "Admin", "data": { ... } }` or `{ "role": "Organizer", "data": { ... } }`
#[derive(Serialize)]
pub struct UserMeResponse {
    pub id: i32,
    pub email: String,
    pub username: String,
    pub role: String,
    pub is_banned: Option<bool>,
    pub currently_boarding: Option<bool>, // The new field
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizer_profile: Option<OrganizerProfile>,
}


// --- The response for the ADMIN /me endpoint ---
// It's simply the full Admin model.
// We can create a type alias for clarity.
pub type AdminMeResponse = Admin;
// In a new file like `src/models/responses.rs`
#[derive(Serialize)]
pub struct EventDetailResponse {
    // We can use #[serde(flatten)] to merge the event fields directly
    #[serde(flatten)]
    pub event: PublicEventDetailView,
    // The tiers field will contain the nested offers
    pub tiers: Vec<TierWithOffersView>,
}