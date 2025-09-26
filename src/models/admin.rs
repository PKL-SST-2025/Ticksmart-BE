use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;



/// A struct containing the public-facing data for an Admin.
#[derive(Serialize, Debug)]
pub struct AdminResponse {
    pub id: i32,
    pub email: String,
    pub username: String,
    // The `admin_role` enum from the DB is converted to a simple string for the JSON response.
    pub role: String,
    pub is_active: bool,
}


/// This Rust enum MUST mirror your PostgreSQL ENUM `admin_role`.
/// The derives are critical for sqlx and serde.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, sqlx::Type, Default)]
// This attribute links the Rust enum to the database type name.
#[sqlx(type_name = "admin_role")]
// This attribute maps Rust's PascalCase variants (Superadmin)
// to the database's lowercase values ('superadmin').
#[sqlx(rename_all = "lowercase")]
pub enum AdminRole {
    Superadmin,
    #[default] // This marks the default variant, matching the DB schema.
    Moderator,
}

// This allows you to easily convert the enum to a string in your handlers.
impl ToString for AdminRole {
    fn to_string(&self) -> String {
        match self {
            AdminRole::Superadmin => "superadmin".to_string(),
            AdminRole::Moderator => "moderator".to_string(),
        }
    }
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct Admin {
    pub id: i32,
    pub email: String,
    pub username: String,
    pub password_hash: String,
    pub role: AdminRole,

    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
}