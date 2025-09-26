// File: src/models/user.rs

use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use validator::Validate;
use crate::utils::validation;
use chrono::{DateTime, NaiveDate, Utc};

// --- 1. Create a Rust enum that mirrors your PostgreSQL `user_role` ENUM ---
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, sqlx::Type, Default)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
pub enum UserRole {
    Organizer,
    #[default] // This marks 'attendee' as the default, matching your schema
    Attendee,
}

impl ToString for UserRole {
    fn to_string(&self) -> String {
        match self {
            UserRole::Organizer => "organizer".to_string(),
            UserRole::Attendee => "attendee".to_string(),
        }
    }
}


// The primary User model, representing a row in the `users` table.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct User {
    pub id: i32,
    pub email: String,
    pub username: String, 
    #[serde(skip)]
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
        
    pub role: UserRole, 


    #[serde(skip)]
    pub password_reset_token: Option<String>,
    #[serde(skip)]
    pub password_reset_expires_at: Option<DateTime<Utc>>,
    pub stripe_customer_id: Option<String>,

    pub currently_boarding: Option<bool>,
    pub is_banned: Option<bool>
}

// Represents the organizer-specific data linked to a user.
#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct OrganizerProfile {
    // Core Keys
    pub user_id: i32,
    pub stripe_account_id: Option<String>,

    // Organizer Info
    pub company_name: Option<String>,
    pub contact_phone: Option<String>,
    pub website_url: Option<String>,
    
    // Business Details for Stripe
    pub business_type: Option<String>,
    pub tax_id: Option<String>,
    pub mcc: Option<String>,

    // Representative Details for Stripe
    pub representative_first_name: Option<String>,
    pub representative_last_name: Option<String>,
    pub representative_dob: Option<NaiveDate>, // `NaiveDate` is the correct type for a DATE column

    // Metadata
    pub created_at: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
}

// The Data Transfer Object (DTO) for creating a new user.
// It now derives `Validate` and defines its own validation rules.
#[derive(Deserialize, Validate)]
pub struct CreateUserPayload {

        #[validate(
        length(min = 3, max = 100, message = "Username must be between 3 and 100 characters."),
        custom(function = "validation::is_safe_text")
    )]
    pub username: String,

    // The `validate` attribute lets us apply various checks.
    // Here, we check the email format using our custom function.
    #[validate(
        length(min = 5, message = "Email must be at least 5 characters long."),
        custom(function = "validation::is_valid_email", message = "Invalid email format.")
    )]
    pub email: String,

    pub password: String,
    pub confirm_password: String,

    // We can make this optional. If the frontend doesn't provide it,
    // we will set it to 'organizer' in our service logic.
    pub role: Option<UserRole>,
}


// Payload for updating a user's password during a password reset.
#[derive(Deserialize)]
pub struct UpdateUserPasswordPayload {
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AdminUpdateUserPayload {
    #[validate(length(min = 3, max = 100))]
    pub username: Option<String>,

    #[validate(email)]
    pub email: Option<String>,
    
    // Admins can change a user's role
    pub role: Option<UserRole>,
    
    // Admins might also want to set a new password for a user
    #[validate(custom(function = "validation::is_strong_password"))]
    pub password: Option<String>,

    pub currently_boarding: Option<bool>,
    pub is_banned: Option<bool>
}

#[derive(Serialize)]
pub struct BulkCreateResponse {
    pub users_created: usize,
}

/// This is the payload for the password reset *action*, after a user has a token.
#[derive(Deserialize, Validate)]
pub struct ResetPasswordPayload {
    #[validate(length(min = 32, message = "Reset token appears to be invalid."))]
    pub token: String,

    #[validate(custom(function = "validation::is_strong_password"))]
    pub new_password: String,
}





#[derive(Deserialize)]
pub struct UpdateRolePayload {
    pub role: UserRole,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UserUpdateProfilePayload {
    #[validate(length(min = 3, max = 100))]
    pub username: Option<String>,

    #[validate(email)]
    pub email: Option<String>,
    
    // The password is optional. If provided, it will be updated.
    pub password: Option<String>,
}