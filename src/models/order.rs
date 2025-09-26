use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// --- THIS IS THE NEW STRUCT for the Admin List View ---
// It includes joined data from the users and events tables for a richer display.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OrderAdminView {
    pub id: Uuid,
    pub user_id: i32,
    pub user_email: String, // Joined from users
    pub event_title: String, // We'll need to join to get this
    pub status: OrderStatus,
    pub total_amount: Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OrderOrganizerView {
    pub id: Uuid,
    pub user_id: i32,
    pub user_name: String, // Joined from users table
    pub event_title: String, // Joined from events table
    pub status: OrderStatus,
    pub total_amount: Decimal,
    pub created_at: DateTime<Utc>,
}


// --- THIS IS THE NEW PAYLOAD for Admin Updates ---
// Admins might need to manually change an order's status (e.g., to 'refunded').
#[derive(Debug, Deserialize, Validate)]
pub struct AdminUpdateOrderPayload {
    // The only field an admin should probably change is the status.
    pub status: OrderStatus,
}


#[derive(Debug, Serialize, Deserialize, sqlx::Type, Default, Clone, Copy)]
#[sqlx(type_name = "order_status", rename_all = "snake_case")]
pub enum OrderStatus {
    #[default]
    Pending,
    Completed,
    Failed,
    Cancelled,
    Refunded,
}


#[derive(sqlx::FromRow)]
pub struct OrderItem {
    pub user_id: i32,
    pub event_id: i32,
    pub ticket_tier_id: i32,
    pub price_paid: Decimal,
    pub quantity: i32,
}

// Represents a row from the 'orders' table.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Order {
    pub id: Uuid,
    pub user_id: i32,
    pub status: OrderStatus,
    pub subtotal: Decimal,
    pub service_fee: Decimal,
    pub total_amount: Decimal,
    pub created_at: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

// Payload for creating a new order. This is the "checkout" action.
// The server will calculate fees and total amount.
#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct CreateOrderPayload {
    // A list of items the user wants to purchase.
    #[validate(length(min = 1, message = "Order must contain at least one item."))]
    pub items: Vec<OrderItemPayload>,
}


// Represents one item in the checkout payload.
#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct OrderItemPayload {
    // The specific offer the user is purchasing.
    pub offer_id: i32,

    // The ID of the specific seat, if this is for a reserved seating event.
    // This would be null for General Admission.
    pub seat_id: Option<i32>,

    // For GA events, the user specifies a quantity.
    // For reserved seating, quantity is implicitly 1 per seat_id.
    #[validate(range(min = 1, message = "Quantity must be at least 1."))]
    pub quantity: i32,
}

// A dedicated response struct for the order creation endpoint.
#[derive(Debug, Serialize)]
pub struct CreateOrderResponse {
    // We can use #[serde(flatten)] if we want to merge the fields,
    // but nesting is often clearer.
    pub order: Order,
    pub stripe_client_secret: String,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct MyOrderView {
    pub id: String,
    pub event_id: i32,
    pub event_title: String,
    pub event_date: DateTime<Utc>,
    pub venue: String, // Will be guaranteed non-null by COALESCE
    pub ticket_type: String, // Will be guaranteed non-null by COALESCE
    pub quantity: i64, // SUM returns a BIGINT, which maps to i64
    pub total_price: Decimal,
    pub status: OrderStatus,
    pub image: String,
}