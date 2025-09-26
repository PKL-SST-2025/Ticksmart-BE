use stripe::{Event, Webhook};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use crate::{
    config::CONFIG,
    errors::AppError,
    service::stripe_service,
    state::AppState,
};

/// POST /webhook/stripe
/// The main handler for all incoming Stripe webhooks.
#[tracing::instrument(skip(app_state, body))]
pub async fn stripe_webhook_handler(
    State(app_state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    // 1. Verify the signature to ensure the request is from Stripe.
    let event = match Webhook::construct_event(&body, headers.get("stripe-signature").and_then(|h| h.to_str().ok()).unwrap_or(""), &CONFIG.stripe_webhook_secret) {
        Ok(event) => event,
        Err(e) => {
            tracing::error!("Failed to construct Stripe event: {}", e);
            return StatusCode::BAD_REQUEST;
        }
    };

    tracing::info!("Received Stripe webhook: {}", event.event_type);

    // 2. Match on the event type and call the appropriate service function.
    let result = match event.data.object {
        stripe::EventObject::PaymentIntent(pi) => {
            match event.event_type {
                stripe::EventType::PaymentIntentSucceeded => {
                    stripe_service::handle_payment_succeeded(&app_state.db_pool, &pi).await
                }
                stripe::EventType::PaymentIntentPaymentFailed => {
                    stripe_service::handle_payment_failed(&app_state.db_pool, &pi).await
                }
                _ => {
                    tracing::warn!("Unhandled PaymentIntent event type: {}", event.event_type);
                    Ok(())
                }
            }
        }
        _ => {
            tracing::warn!("Unhandled webhook object type");
            Ok(())
        }
    };
    
    // 3. Respond to Stripe.
    if let Err(e) = result {
        tracing::error!("Webhook handler failed to process event: {:?}", e);
        // Returning an error tells Stripe to retry the webhook.
        StatusCode::INTERNAL_SERVER_ERROR
    } else {
        // Returning OK tells Stripe we've successfully handled it.
        StatusCode::OK
    }
}