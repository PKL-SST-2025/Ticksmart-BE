use crate::{errors::AppError, models::{order::{OrderItem, OrderItemPayload}, Ticket}};
use rust_decimal::Decimal;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

/// Generates and inserts all necessary tickets for a completed order,
/// and returns the newly created tickets.
pub async fn create_tickets_for_order(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<Vec<Ticket>, AppError> {
    // 1. Fetch the line items for the order.
    let order_items: Vec<OrderItem> = sqlx::query_as!(
        OrderItem,
        r#"
        SELECT 
            o.user_id,
            tt.event_id,
            oi.ticket_tier_id,
            oi.unit_price as price_paid,
            oi.quantity
        FROM order_items oi
        JOIN orders o ON oi.order_id = o.id
        JOIN ticket_tiers tt ON oi.ticket_tier_id = tt.id
        WHERE oi.order_id = $1
        "#,
        order_id
    )
    .fetch_all(&mut **tx)
    .await?;

    if order_items.is_empty() {
        // This is a critical check. If an order has no items, something is wrong.
        tracing::error!("Attempted to create tickets for order {} which has no items.", order_id);
        return Err(AppError::InternalServerError("Cannot create tickets for an empty order.".to_string()));
    }

    // 2. Prepare to collect the newly created tickets.
    let mut created_tickets = Vec::new();

    // 3. Loop through the items and generate tickets.
    for item in order_items {
        for _ in 0..item.quantity {
            // Use RETURNING * to get the full ticket record after insertion.
            let ticket = sqlx::query_as!(
                Ticket,
                r#"
                INSERT INTO tickets 
                    (order_id, user_id, event_id, ticket_tier_id, price_paid)
                VALUES ($1, $2, $3, $4, $5)
                RETURNING 
                    id, order_id, user_id, event_id, ticket_tier_id, seat_id, 
                    price_paid, qr_code_data, status AS "status: _", created_at, checked_in_at
                "#,
                order_id,
                item.user_id,
                item.event_id,
                item.ticket_tier_id,
                item.price_paid
            )
            .fetch_one(&mut **tx)
            .await?;
            
            created_tickets.push(ticket);
        }
    }
    
    // 4. Return the collected tickets.
    Ok(created_tickets)
}