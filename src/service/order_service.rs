use crate::{
    db::{order_query, organizer_query, payment_query},
    errors::AppError,
    models::{order::{AdminUpdateOrderPayload, MyOrderView, OrderAdminView, OrderOrganizerView}, user::AdminUpdateUserPayload, CreateOrderPayload, Order},
    utils::{self, validation},
};
use sqlx::PgPool;
  use num_traits::ToPrimitive;
use uuid::Uuid;

// We would have a stripe_client module to interact with the Stripe API
// For now, we'll just define a placeholder struct.
pub struct StripeClient;
impl StripeClient {
    // This function would call the Stripe API to create a PaymentIntent
    pub async fn create_payment_intent(
        &self,
        amount: i64, // Stripe expects amount in cents
        currency: &str,
    ) -> Result<(String, String), AppError> {
        // In a real app:
        // let params = ...
        // let pi = stripe::PaymentIntent::create(&self.client, params).await?;
        // Ok((pi.id, pi.client_secret.unwrap_or_default()))

        // Placeholder for compilation:
        let placeholder_id = format!("pi_{}", uuid::Uuid::new_v4().simple());
        let placeholder_secret = format!("pi_{}_secret_{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
        Ok((placeholder_id, placeholder_secret))
    }
}

/// The primary service function for starting a checkout process.
/// It creates a pending order, locks inventory, and generates a payment intent.
/// This is a transactional operation.
pub async fn create_order(
    pool: &PgPool,    
    stripe_client: &utils::stripe_client::StripeClient,
    user_id: i32,
    payload: &CreateOrderPayload,
) -> Result<(Order, String), AppError> {
    validation::validate_payload(payload)?;

    let mut tx = pool.begin().await?;
    
    // --- THIS IS THE NEW LOGIC ---
    // 1. Determine the organizer of this event.
    //    We need this to find their Stripe Connect account.
    //    This query assumes all items in a cart are for the same event.
    let first_item = payload.items.get(0).ok_or_else(|| AppError::BadRequest("Order must contain at least one item.".to_string()))?;
    let event_info: (i32,) = sqlx::query_as("SELECT e.organizer_id FROM events e JOIN ticket_tiers tt ON e.id = tt.event_id JOIN offers o ON tt.id = o.ticket_tier_id WHERE o.id = $1")
        .bind(first_item.offer_id).fetch_one(&mut *tx).await?;
    let organizer_id = event_info.0;

    // 2. Fetch the organizer's Stripe Connect Account ID.
    let stripe_connect_id = organizer_query::get_stripe_account_id_by_user_id(pool, organizer_id).await?
        .ok_or_else(|| AppError::BadRequest("The event organizer has not configured their payment account.".to_string()))?;

    // 3. Create the pending order in our database.
    const ORDER_EXPIRY_MINUTES: i64 = 15;
    let order = order_query::create_pending_order(&mut tx, user_id, payload, ORDER_EXPIRY_MINUTES).await?;
    
    // 4. Calculate amounts for Stripe (in cents).
    let total_amount_cents = (order.total_amount * rust_decimal::Decimal::from(100)).to_i64()
        .ok_or_else(|| AppError::InternalServerError("Failed to convert total amount to cents".to_string()))?;
    let platform_fee_cents = (order.service_fee * rust_decimal::Decimal::from(100)).to_i64()
        .ok_or_else(|| AppError::InternalServerError("Failed to convert fee to cents".to_string()))?;

    // 5. Create a connected Payment Intent with Stripe.
    let (pi_id, client_secret) = stripe_client
        .create_connected_payment_intent(
            total_amount_cents,
            "usd", // Or your desired currency
            &stripe_connect_id,
            platform_fee_cents,
            &order.id.to_string()
        )
        .await?;

    // 6. Create the pending payment record in our DB.
    payment_query::create_pending_payment(&mut tx, order.id, order.total_amount, &pi_id).await?;

    // 7. If everything succeeded, commit the transaction.
    tx.commit().await?;

    Ok((order, client_secret))
}

// --- NEW Admin-level services ---

pub async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<Order, AppError> {
    order_query::get_by_id(pool, id).await
}

pub async fn update_status(pool: &PgPool, id: Uuid, payload: &AdminUpdateOrderPayload) -> Result<Order, AppError> {
    validation::validate_payload(payload)?;
    order_query::update_status(pool, id, payload.status).await;
    order_query::get_by_id(pool, id).await
}

pub async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    order_query::delete(pool, id).await
}

pub async fn list_all_admin_view(pool: &PgPool) -> Result<Vec<OrderAdminView>, AppError> {
    order_query::list_all_admin_view(pool).await
}

// --- NEW Organizer-specific services ---
/// Service to list all orders for a specific organizer.
pub async fn list_by_organizer(pool: &PgPool, organizer_id: i32) -> Result<Vec<OrderOrganizerView>, AppError> {
    order_query::list_by_organizer(pool, organizer_id).await
}

/// Service for an organizer to get a single one of their orders.
/// The authorization check is handled at the database query level.
pub async fn get_by_id_for_organizer(pool: &PgPool, order_id: Uuid, organizer_id: i32) -> Result<Order, AppError> {
    order_query::get_by_id_for_organizer(pool, order_id, organizer_id).await
}

// --- NEW User-specific service ---
/// Service to list all orders for the authenticated user.
pub async fn list_for_user(pool: &PgPool, user_id: i32) -> Result<Vec<MyOrderView>, AppError> {
    order_query::list_for_user(pool, user_id).await
}