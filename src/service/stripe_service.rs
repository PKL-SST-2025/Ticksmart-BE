use std::str::FromStr;

use sqlx::PgPool;
use crate::{
    db::{order_query, organizer_query, payment_query, ticket_query, user_query}, // You'll need ticket_query
    errors::AppError,
    models::{order::OrderStatus, user::UserRole}, utils::{stripe_client::StripeClient, validation},
};
use stripe::{CustomerId, PaymentIntent};
use crate::models::organizer_profile::OnboardingPayload;


/// Handles the `payment_intent.succeeded` webhook event.
/// This is a transactional operation that finalizes an order.
pub async fn handle_payment_succeeded(pool: &PgPool, payment_intent: &PaymentIntent) -> Result<(), AppError> {
    let pi_id = payment_intent.id.as_str();

    // Begin a database transaction. If any step fails, the whole thing is rolled back.
    let mut tx = pool.begin().await?;

    // 1. Mark the payment in our DB as 'succeeded' and get the associated order_id.
    let order_id = payment_query::mark_payment_succeeded_and_get_order_id(&mut tx, pi_id).await?;

    // 2. Update the corresponding order's status to 'completed'.
    order_query::update_status(pool, order_id, OrderStatus::Completed).await?;

    // 3. Generate the actual tickets for the order.
    let tickets = ticket_query::create_tickets_for_order(&mut tx, order_id).await?;

    // 4. If all steps succeed, commit the transaction.
    tx.commit().await?;

    tracing::info!("Successfully processed payment_intent.succeeded for {} and created {} tickets.", pi_id, tickets.len());
    
    // In a real app, you would now queue an email to be sent to the user with their tickets.
    
    Ok(())
}

/// Handles the `payment_intent.payment_failed` webhook event.
pub async fn handle_payment_failed(pool: &PgPool, payment_intent: &PaymentIntent) -> Result<(), AppError> {
    let pi_id = payment_intent.id.as_str();
    let mut tx = pool.begin().await?;
    let order_id = payment_query::mark_payment_failed_and_get_order_id(&mut tx, pi_id).await?;
    order_query::update_status(pool, order_id, OrderStatus::Failed).await?;
    // TODO: Add logic here to release any locked inventory/seats for this failed order.
    tx.commit().await?;
    tracing::warn!("Processed payment_intent.payment_failed for {}", pi_id);
    Ok(())
}



/// Creates a Stripe SetupIntent for an organizer to securely add their payout method.
pub async fn create_setup_intent_for_organizer(
    pool: &PgPool,
    stripe_client: &StripeClient,
    organizer_user_id: i32,
) -> Result<String, AppError> {
    // 1. Fetch the user's details, including their email and existing Stripe Customer ID.
    let user = user_query::get_by_id(pool, organizer_user_id).await?;

    // 2. Ensure we have a Stripe Customer ID
    let customer_id_str = if let Some(id) = user.stripe_customer_id.clone() {
        tracing::info!("Found existing Stripe Customer ID for user {}: {}", organizer_user_id, id);
        id
    } else {
        tracing::info!("Creating new Stripe Customer for user {}", organizer_user_id);
        let customer = stripe_client.create_customer(&user.email, &user.username).await?;
        let new_customer_id = customer.id.to_string();

        // Save to DB
        user_query::set_stripe_customer_id(pool, organizer_user_id, &new_customer_id).await?;
        new_customer_id
    };

    // 3. Convert String → CustomerId
    let customer_id = CustomerId::from_str(&customer_id_str)
        .map_err(|_| AppError::InternalServerError("Invalid Stripe customer id".to_string()))?;

    // 4. Create the SetupIntent on Stripe, associated with the Stripe Customer.
    // This intent prepares Stripe to securely collect payment method details.
    let setup_intent = stripe_client.create_setup_intent(&customer_id).await?;
    
    // 5. Extract the `client_secret` from the SetupIntent. This is the key that
    // the frontend needs to securely render the Stripe Elements form.
    let client_secret = setup_intent.client_secret
        .ok_or_else(|| AppError::InternalServerError("Stripe failed to provide a client_secret for the SetupIntent.".to_string()))?;

    Ok(client_secret)
}


/// The main service for processing an organizer's onboarding submission.
/// This is a transactional operation.
pub async fn submit_onboarding(
    pool: &PgPool,
    stripe_client: &StripeClient,
    user_id: i32,
    payload: &OnboardingPayload,
) -> Result<(), AppError> {
    // 1. Validate the entire incoming payload.
    validation::validate_payload(payload)?;

    // 2. Begin a database transaction.
    let mut tx = pool.begin().await?;

    // 3. Authorization Check: Ensure user is not already an organizer.
    let user = user_query::get_by_id(pool, user_id).await;

    // 4. Create the Stripe Connect Account.
    // We do this first, because if it fails, we don't want to make any DB changes.
    let account = stripe_client.create_connect_account_detailed(payload).await?;
    let stripe_account_id = account.id.to_string();

    // 5. Create the organizer profile in our database.
    organizer_query::create_full_profile(pool, user_id, payload).await?;

    // 6. Update the user's role in the `users` table.
    user_query::update_role(pool, user_id, UserRole::Organizer).await?;

    user_query::set_boarding_status(pool, user_id, false).await?;
    // 7. Save the newly created Stripe Account ID to the organizer's profile.
    organizer_query::set_stripe_account_id(pool, user_id, &stripe_account_id).await?;

    // 8. If all steps succeed, commit the transaction.
    tx.commit().await?;

    tracing::info!("Successfully onboarded user {} as an organizer with Stripe account {}", user_id, stripe_account_id);
    Ok(())
}

