use crate::{
    errors::AppError, models::{auth::AuthenticatedUser, order::{AdminUpdateOrderPayload, MyOrderView, OrderAdminView, OrderOrganizerView}, CreateOrderPayload, Order}, service::order_service::{self, StripeClient}, utils, AppState
};
use crate::models::order::CreateOrderResponse;
use axum::{
    extract::{Extension, State, Path},
    http::StatusCode,
    Json,
};

use uuid::Uuid;

/// Handler to initiate the checkout process.
/// Creates a pending order, locks inventory, and returns a Stripe client secret.
/// POST /api/orders
pub async fn create_order(
    State(app_state): State<AppState>,
    // --- THIS IS THE FIX (Part 2): Extract the full struct ---
    Extension(auth_user): Extension<AuthenticatedUser>,
    Json(payload): Json<CreateOrderPayload>,
) -> Result<(StatusCode, Json<CreateOrderResponse>), AppError> {
    // The service now requires the StripeClient from the AppState
            let stripe_wrapper = utils::stripe_client::StripeClient {
        client: (*app_state.stripe_client).clone(),
    };


    let (order, stripe_client_secret) =
        order_service::create_order(
            &app_state.db_pool, 
            &stripe_wrapper, // Pass the client
            auth_user.id, 
            &payload
        )
        .await?;

    let response = CreateOrderResponse {
        order,
        stripe_client_secret,
    };

    Ok((StatusCode::CREATED, Json(response)))
}


// --- ADMIN-ONLY Endpoints ---

/// GET /api/admin/orders - List all orders
pub async fn list_all_orders_admin(State(app_state): State<AppState>) -> Result<Json<Vec<OrderAdminView>>, AppError> {
    let orders = order_service::list_all_admin_view(&app_state.db_pool).await?;
    Ok(Json(orders))
}

/// GET /api/admin/orders/:id - Get a single order by ID
pub async fn get_order_by_id_admin(
    State(app_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Order>, AppError> {
    let order = order_service::get_by_id(&app_state.db_pool, id).await?;
    Ok(Json(order))
}

/// PATCH /api/admin/orders/:id - Update an order's status
pub async fn update_order_admin(
    State(app_state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<AdminUpdateOrderPayload>,
) -> Result<Json<Order>, AppError> {
    let updated_order = order_service::update_status(&app_state.db_pool, id, &payload).await?;
    Ok(Json(updated_order))
}

/// DELETE /api/admin/orders/:id - Delete an order
pub async fn delete_order_admin(
    State(app_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    order_service::delete(&app_state.db_pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/organizer/orders - List all orders for the authenticated organizer
pub async fn list_orders_organizer(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>, // The authenticated organizer
) -> Result<Json<Vec<OrderOrganizerView>>, AppError> {
    // We pass the organizer's ID from their token to the service.
    let orders = order_service::list_by_organizer(&app_state.db_pool, auth_user.id).await?;
    Ok(Json(orders))
}

/// GET /api/organizer/orders/:id - Get a single order, with ownership check
pub async fn get_order_by_id_organizer(
    State(app_state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<Json<Order>, AppError> {
    let order = order_service::get_by_id_for_organizer(&app_state.db_pool, id, auth_user.id).await?;
    Ok(Json(order))
}


/// GET /api/orders/my-orders - List all orders for the authenticated user
pub async fn list_my_orders(
    State(app_state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>, // The authenticated user
) -> Result<Json<Vec<MyOrderView>>, AppError> {
    // We pass the user's ID from their token to the service.
    let orders = order_service::list_for_user(&app_state.db_pool, auth_user.id).await?;
    Ok(Json(orders))
}

