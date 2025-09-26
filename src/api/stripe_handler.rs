use crate::{
    config::CONFIG, db::organizer_query, errors::AppError, models::{auth::AuthenticatedUser, organizer_profile}, service::stripe_service, utils::stripe_client::StripeClient, AppState
};
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    routing::{post, Router},
    Json,
};
use serde::Serialize;
use serde_json::Value;
use stripe::{AccountId, CustomerId, SetupIntent};

// --- Response Struct ---
#[derive(Serialize)]
pub struct CreateSetupIntentResponse {
    pub client_secret: String,
}
use stripe::{Client, CreateSetupIntent};

use crate::models::organizer_profile::OnboardingPayload;


/// POST /api/organizer/stripe/setup-intent
/// Creates and returns a SetupIntent client_secret for the authenticated organizer.
#[tracing::instrument(skip(app_state, auth_user))]
pub async fn create_setup_intent_handler(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>, // From your auth guard
) -> Result<(StatusCode, Json<SetupIntentResponse>), AppError> {

    let stripe_wrapper = StripeClient {
        client: (*app_state.stripe_client).clone(),
    };

    let client_secret = stripe_service::create_setup_intent_for_organizer(
        &app_state.db_pool,
        &stripe_wrapper,
        auth_user.id,
    )
    .await?;

    Ok((StatusCode::CREATED, Json(SetupIntentResponse { client_secret })))
}

#[derive(Serialize)]
pub struct SetupIntentResponse {
    pub client_secret: String,
}

/// POST /api/organizer/onboarding
/// Handles the submission of the entire multi-step organizer onboarding form.
#[tracing::instrument(skip(app_state, auth_user, payload))]
pub async fn submit_onboarding_handler(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>, // Authenticated user
    Json(payload): Json<OnboardingPayload>,
) -> Result<StatusCode, AppError> {
        let stripe_wrapper = StripeClient {
        client: (*app_state.stripe_client).clone(),
    };

    stripe_service::submit_onboarding(
        &app_state.db_pool,
        &stripe_wrapper,
        auth_user.id,
        &payload,
    )
    .await?;

    Ok(StatusCode::NO_CONTENT)
}




/// POST /api/organizer/stripe/account-session
/// Creates a session for rendering a Stripe Embedded Component (reqwest/manual).

pub async fn create_account_session_handler(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<Json<Value>, AppError> {
    // 1) Fetch organizer profile & stripe account id from DB (same as you already do)
    let organizer_profile = organizer_query::find_by_user_id(&app_state.db_pool, auth_user.id)
        .await?
        .ok_or_else(|| AppError::Sqlx(sqlx::Error::RowNotFound))?;

    let stripe_account_id = organizer_profile.stripe_account_id
        .ok_or_else(|| AppError::BadRequest("Stripe account not connected.".to_string()))?;

    // 2) Get your platform secret key from AppState.
    //    Replace `app_state.config.stripe_secret_key` with your actual field if different.
    let stripe_secret = &CONFIG.stripe_secret_key;
    if stripe_secret.is_empty() {
        return Err(AppError::InternalServerError(
            "Missing Stripe API key in server config".into(),
        ));
    }
    
    // 3) Build reqwest client and form body
    let client = reqwest::Client::new();

    // Stripe expects nested form fields like components[payouts][enabled]=true
    let form = [
        ("account", stripe_account_id.clone()),                        // account: acct_...
        ("components[payouts][enabled]", "true".to_string()),          // enable payouts component
        ("components[payments][enabled]", "true".to_string()),          // enable payouts component
        ("components[balances][enabled]", "true".to_string()),          // enable payouts component
        ("components[payment_details][enabled]", "true".to_string()),          // enable payouts component
        // Add more component options if needed, for example:
        // ("components[account_onboarding][enabled]", "true".to_string()),
    ];

    // 4) Send request to Stripe API
    let resp = client
        .post("https://api.stripe.com/v1/account_sessions")
         .header("Authorization", format!("Bearer {}", stripe_secret))
        .form(&form)
        .send()
        .await
        .map_err(|e| AppError::InternalServerError(format!("Stripe request failed: {}", e)))?;

    // 5) Check status and parse JSON
    let status = resp.status();
    let body_json: Value = resp
        .json()
        .await
        .map_err(|e| AppError::InternalServerError(format!("Failed parsing Stripe response JSON: {}", e)))?;

    if !status.is_success() {
        // Return some useful error info (don't leak secrets)
        let err_msg = body_json
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
            .unwrap_or("Unknown Stripe error");
        return Err(AppError::StripeError(format!("Stripe API error: {}", err_msg)));
    }

    // 6) Extract client_secret and respond
    let client_secret = body_json
        .get("client_secret")
        .cloned()
        .ok_or_else(|| AppError::InternalServerError("Stripe response missing client_secret".to_string()))?;

    Ok(Json(serde_json::json!({ "client_secret": client_secret })))
}
