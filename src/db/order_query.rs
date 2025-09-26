use crate::{
    errors::AppError,
    models::{order::{AdminUpdateOrderPayload, MyOrderView, OrderAdminView, OrderOrganizerView}, CreateOrderPayload, Order, OrderStatus},
};
use rust_decimal::Decimal;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

/// Creates a new order in a 'pending' state and locks the associated seats/inventory.
/// This is the first step in the checkout process and MUST be executed within a transaction.
/// It calculates the total price based on the items provided.
pub async fn create_pending_order(
    tx: &mut Transaction<'_, Postgres>,
    user_id: i32,
    payload: &CreateOrderPayload,
    order_expiry_minutes: i64,
) -> Result<Order, AppError> {
    // 1. Calculate totals and gather item details from the database
    let mut subtotal = Decimal::ZERO;
    let service_fee_per_ticket = Decimal::new(250, 2); // Example: $2.50 fee

    for item in &payload.items {
        let offer_price: (Decimal,) = sqlx::query_as("SELECT price FROM offers WHERE id = $1")
            .bind(item.offer_id)
            .fetch_one(&mut **tx)
            .await?;
        
        subtotal += offer_price.0 * Decimal::from(item.quantity);

        // 2. Lock the inventory
        if let Some(seat_id) = item.seat_id {
            // Lock a specific seat for reserved seating
            let result = sqlx::query!(
                "UPDATE event_seats SET status = 'locked'
                 WHERE event_id = (SELECT tt.event_id FROM ticket_tiers tt JOIN offers o ON tt.id = o.ticket_tier_id WHERE o.id = $1)
                 AND seat_id = $2 AND status = 'available'",
                item.offer_id,
                seat_id
            )
            .execute(&mut **tx)
            .await?;
            if result.rows_affected() == 0 {
                return Err(AppError::BadRequest(format!("Seat {} is no longer available.", seat_id)));
            }
        } else {
            // Decrement inventory for General Admission
            let result = sqlx::query!(
                "UPDATE offers SET quantity_sold = quantity_sold + $1
                 WHERE id = $2 AND (quantity_for_sale - quantity_sold) >= $1",
                item.quantity,
                item.offer_id
            )
            .execute(&mut **tx)
            .await?;
            if result.rows_affected() == 0 {
                return Err(AppError::BadRequest("Not enough tickets available for this offer.".to_string()));
            }
        }
    }
    
    let total_service_fee = service_fee_per_ticket * Decimal::from(payload.items.iter().map(|i| i.quantity as u64).sum::<u64>());
    let total_amount = subtotal + total_service_fee;
    let expires_at = chrono::Utc::now() + chrono::Duration::minutes(order_expiry_minutes);

    // 3. Create the 'pending' order record
    let order = sqlx::query_as!(
        Order,
        r#"
        INSERT INTO orders (user_id, subtotal, service_fee, total_amount, expires_at, status)
        VALUES ($1, $2, $3, $4, $5, 'pending')
        RETURNING id, user_id, status AS "status: _", subtotal, service_fee, total_amount, created_at, last_updated, expires_at
        "#,
        user_id,
        subtotal,
        total_service_fee,
        total_amount,
        expires_at
    )
    .fetch_one(&mut **tx)
    .await?;

    Ok(order)
}

// --- NEW "GET BY ID" for a single order ---
pub async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<Order, AppError> {
    sqlx::query_as!(
        Order,
        r#"SELECT id, user_id, status AS "status: _", subtotal, service_fee, total_amount, created_at, last_updated, expires_at FROM orders WHERE id = $1"#,
        id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}

/// Updates the status of an order.
/// This MUST be called within a transaction to ensure data integrity with payments.
pub async fn update_status(
    pool: &PgPool,
    order_id: Uuid,
    new_status: OrderStatus,
) -> Result<(), AppError> {
    let result = sqlx::query!(
        "UPDATE orders SET status = $1 WHERE id = $2",
        new_status as _, // Cast the Rust enum to the corresponding PG enum
        order_id
    )
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        Err(AppError::Sqlx(sqlx::Error::RowNotFound))
    } else {
        Ok(())
    }
}

// --- NEW "DELETE" for an admin ---
pub async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM orders WHERE id = $1", id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        Err(AppError::Sqlx(sqlx::Error::RowNotFound))
    } else {
        Ok(())
    }
}

// --- NEW "LIST ALL" for the Admin Dashboard ---
// This query is more complex as it joins multiple tables.
pub async fn list_all_admin_view(pool: &PgPool) -> Result<Vec<OrderAdminView>, AppError> {
    // --- THIS IS THE DEFINITIVE FIX ---
    // We cast the entire subquery expression to `::TEXT`.
    // This removes all ambiguity for the sqlx macro.
    sqlx::query_as!(
        OrderAdminView,
        r#"
        SELECT 
            o.id, 
            o.user_id, 
            u.email as user_email,
            (
                COALESCE(
                    (SELECT e.title FROM events e JOIN tickets t ON e.id = t.event_id WHERE t.order_id = o.id LIMIT 1), 
                    'Event Not Found'
                )
            )::TEXT as "event_title!",
            o.status AS "status: _",
            o.total_amount,
            o.created_at
        FROM orders o
        JOIN users u ON o.user_id = u.id
        ORDER BY o.created_at DESC
        "#
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}

/// Updates an order's status to 'completed'.
pub async fn mark_order_completed(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE orders SET status = 'completed' WHERE id = $1 AND status = 'pending'",
        order_id
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

// --- THIS IS THE NEW FUNCTION for Organizers ---
/// Lists all orders for events belonging to a specific organizer.
/// This query performs the necessary JOINs to get user and event names.
pub async fn list_by_organizer(pool: &PgPool, organizer_id: i32) -> Result<Vec<OrderOrganizerView>, AppError> {
    // This query is more complex as it needs to join across several tables
    // to ensure we only get orders for the correct organizer.
    // The path is: orders -> tickets -> events -> check organizer_id
    sqlx::query_as!(
        OrderOrganizerView,
        r#"
        SELECT DISTINCT ON (o.id)
            o.id,
            o.user_id,
            u.username as user_name,
            e.title as event_title,
            o.status AS "status: _",
            o.total_amount,
            o.created_at
        FROM orders o
        JOIN users u ON o.user_id = u.id
        -- We join through the tickets table to link an order to an event
        JOIN tickets t ON o.id = t.order_id
        JOIN events e ON t.event_id = e.id
        WHERE e.organizer_id = $1
        ORDER BY o.id, o.created_at DESC
        "#,
        organizer_id
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}

/// Fetches a single order, but ONLY if it belongs to an event owned by the specified organizer.
/// This is a crucial security check.
pub async fn get_by_id_for_organizer(pool: &PgPool, order_id: Uuid, organizer_id: i32) -> Result<Order, AppError> {
    sqlx::query_as!(
        Order,
        r#"
        SELECT 
            o.id, o.user_id, o.status AS "status: _", o.subtotal, o.service_fee, 
            o.total_amount, o.created_at, o.last_updated, o.expires_at
        FROM orders o
        JOIN tickets t ON o.id = t.order_id
        JOIN events e ON t.event_id = e.id
        WHERE o.id = $1 AND e.organizer_id = $2
        LIMIT 1
        "#,
        order_id,
        organizer_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}




/// Lists all orders for a specific user, joining with other tables to get rich data for the UI.
pub async fn list_for_user(pool: &PgPool, user_id: i32) -> Result<Vec<MyOrderView>, AppError> {
    sqlx::query_as!(
        MyOrderView,
        r#"
        SELECT
            ('TKS-' || LPAD(CAST(ROW_NUMBER() OVER (ORDER BY o.created_at DESC) AS TEXT), 3, '0'))::TEXT AS "id!",
            e.id as "event_id!",
            e.title as "event_title!",
            e.start_time as "event_date!",
            
            COALESCE(v.name, 'Venue Not Assigned')::TEXT as "venue!",
            
            COALESCE(
                (SELECT tt.name FROM ticket_tiers tt JOIN order_items oi ON tt.id = oi.ticket_tier_id WHERE oi.order_id = o.id LIMIT 1),
                'N/A'
            )::TEXT as "ticket_type!",
            
            COALESCE(
                (SELECT SUM(oi.quantity) FROM order_items oi WHERE oi.order_id = o.id),
                0
            )::BIGINT as "quantity!",
            
            o.total_amount as "total_price!",
            o.status as "status: _",
            
            -- --- THIS IS THE CRITICAL FIX ---
            -- We cast the placeholder string to TEXT and add the "!" override hint.
            'https://images.unsplash.com/photo-1483412033650-1015ddeb83d1?w=800&h=600&fit=crop'::TEXT as "image!"

        FROM orders o
        -- We must join through tickets to find the event. A simple JOIN is fine here.
        JOIN tickets t ON o.id = t.order_id
        JOIN events e ON t.event_id = e.id
        LEFT JOIN venues v ON e.venue_id = v.id
        WHERE o.user_id = $1
        -- Using DISTINCT ON is safer to prevent duplicate orders if an order has multiple tickets
        GROUP BY o.id, e.id, v.id
        ORDER BY o.created_at DESC
        "#,
        user_id
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)
}

