    use crate::{
        middleware::{
            admin_guard::admin_guard, auth_guard::auth_guard, csrf_guard::csrf_guard, organizer_guard::organizer_guard,
        },
        AppState,
    };
    use axum::{
        middleware,
        routing::{delete, get, patch, post},
        Router,
        extract::State
    };
    use tower::Layer;

    // Declare all the handler modules we've created.
    pub mod attraction_handler;
    pub mod auth_handler;
    pub mod category_handler;
    pub mod csrf_handler;
    pub mod event_handler;
    pub mod order_handler;
    pub mod payment_handler;
    pub mod pricing_handler;
    pub mod seating_handler;
    pub mod ticket_handler;
    pub mod user_handler;
    pub mod venue_handler;
    pub mod organizer_handler; // <-- ADD the new handler module
    pub mod webhook_handler; // <-- ADD the new handler module
    pub mod stripe_handler; // <-- ADD the new handler module

    /// Assembles the master router for all API endpoints with a clear, hierarchical structure.
    pub fn api_router(app_state: AppState) -> Router<AppState> {
        // ========================================================================
        // 1. PUBLIC ROUTES (No Auth Required)
        //    These are primarily for fetching public data.
        // ========================================================================
        let public_routes = Router::new()
            // Public Event Info
            .route("/events", get(event_handler::list_published_events))
            .route("/events/:id", get(event_handler::get_event_by_id))
            .route("/events/:event_id/offers", get(pricing_handler::list_public_offers_for_event))
            .route("/events/:event_id/tiers", get(pricing_handler::list_tiers_for_event))
            .route("/events/:event_id/seat-map", get(seating_handler::get_seat_map_for_event))
            // Public Venue & Attraction Info
            .route("/venues", get(venue_handler::list_venues_public))
            .route("/venues/:id", get(venue_handler::get_venue_by_id_public))

            .route("/attractions", get(attraction_handler::list_attractions_public))
            .route("/attractions/:id", get(attraction_handler::get_attraction_by_id_public))
            // Public Category Info
            .route("/categories/segments", get(category_handler::list_segments))
            .route("/categories/segments/:segment_id/genres", get(category_handler::list_genres_by_segment))
            .route("/categories/genres/:genre_id/sub-genres", get(category_handler::list_sub_genres_by_genre));

        // ========================================================================
        // 2. AUTHENTICATION ROUTES (Public, but for state changes)
        // ========================================================================
        let auth_routes = Router::new()
            .route("/register", post(auth_handler::register))
            .route("/login", post(auth_handler::login))
            .route("/logout", post(auth_handler::logout))
            .route("/admin/login", post(auth_handler::admin_login))
            .route("/reset-password-otp", post(user_handler::reset_password_with_otp_handler))
            
            ;


        // ========================================================================
        // 3. AUTHENTICATED USER ROUTES (Requires any valid login)
        // ========================================================================
        let user_protected_routes = Router::new()
            .route("/auth/me", get(auth_handler::get_user_me))

            .route("/users/me", patch(user_handler::update_me))
            .route("/orders/my-orders", get(order_handler::list_my_orders))

            .route("/me/tickets", post(ticket_handler::get_my_tickets))
            .route("/orders", post(order_handler::create_order))
            
            .layer(middleware::from_fn_with_state(app_state.clone(), auth_guard));

        // ========================================================================
        // 4. ORGANIZER PROTECTED ROUTES (Requires 'organizer' or 'admin' role)
        // ========================================================================
        let organizer_protected_routes = Router::new()
            // Event Management
            .route("/events", get(event_handler::list_organizer_events).post(event_handler::create_event))
            .route("/events/:id", patch(event_handler::update_event).delete(event_handler::delete_event))

            .route("/venues", post(venue_handler::create_venue_organizer))
            .route("/venues/:id", patch(venue_handler::update_venue_organizer).delete(venue_handler::delete_venue_organizer))

            // Pricing Management
            .route("/events/:event_id/tiers", post(pricing_handler::create_ticket_tier))
            .route("/tiers/:id", patch(pricing_handler::update_ticket_tier).delete(pricing_handler::delete_ticket_tier))
            .route("/tiers/:tier_id/offers", post(pricing_handler::create_offer))
            .route("/offers/:id", patch(pricing_handler::update_offer).delete(pricing_handler::delete_offer))
            
            // Attraction Management
            .route("/attractions", post(attraction_handler::create_attraction_organizer).get(attraction_handler::list_attractions_organizer))
            .route("/attractions/:id", patch(attraction_handler::update_attraction_organizer).delete(attraction_handler::delete_attraction_organizer))

            // Lineup Management
            .route("/events/:event_id/attractions", post(attraction_handler::add_attraction_to_event))
            .route("/events/:event_id/attractions/:attraction_id", delete(attraction_handler::remove_attraction_from_event))
            // Order Management
            .route("/orders", get(order_handler::list_orders_organizer))
            .route("/orders/:id", get(order_handler::get_order_by_id_organizer))
            // Onboarding is for any authenticated user who wants to become an organizer
            .route("/stripe/onboarding", post(stripe_handler::submit_onboarding_handler))
            .route("/stripe/account-session", post(stripe_handler::create_account_session_handler))
            .route("/stripe/setup-intent-handler", post(stripe_handler::create_setup_intent_handler))
            .layer(middleware::from_fn(organizer_guard));

        // ========================================================================
        // 5. ADMIN PROTECTED ROUTES (Requires 'admin' role)
        // ========================================================================
        let admin_protected_routes = Router::new()
            .route("/auth/me", get(auth_handler::get_admin_me))

            // User Management
            .route("/users", get(user_handler::list_users).post(user_handler::create_user))
            .route("/users/:id", get(user_handler::get_user_by_id).patch(user_handler::update_user).delete(user_handler::delete_user))
            // Venue Management
            .route("/venues", post(venue_handler::create_venue_admin))
            .route("/venues/:id", patch(venue_handler::update_venue_admin).delete(venue_handler::delete_venue_admin))
            // Attraction Management
            .route("/attractions", post(attraction_handler::create_attraction_admin))
            .route("/attractions/:id", patch(attraction_handler::update_attraction_admin).delete(attraction_handler::delete_attraction_admin))
            // Category Management
            .route("/categories/segments", post(category_handler::create_segment))
            .route("/categories/segments/:id", patch(category_handler::update_segment).delete(category_handler::delete_segment))
            .route("/categories/segments/:segment_id/genres", post(category_handler::create_genre))
            .route("/categories/genres/:id", patch(category_handler::update_genre).delete(category_handler::delete_genre))
            .route("/categories/genres/:genre_id/sub-genres", post(category_handler::create_sub_genre))
            .route("/categories/sub-genres/:id", patch(category_handler::update_sub_genre).delete(category_handler::delete_sub_genre))
            // Order & Payment Management
            .route("/orders", get(order_handler::list_all_orders_admin))
            .route("/orders/:id", get(order_handler::get_order_by_id_admin).patch(order_handler::update_order_admin).delete(order_handler::delete_order_admin))


            .route("/payments", get(  "da")) // Assuming you have this handler
            .layer(middleware::from_fn(admin_guard));

        // ========================================================================
        // 6. WEBHOOK ROUTES (No Auth, No CSRF)
        // ========================================================================
        let webhook_routes = Router::new()
            .route("/stripe", post(webhook_handler::stripe_webhook_handler));

        // ========================================================================
        // 7. ASSEMBLE THE FINAL ROUTER
        // ========================================================================
        Router::new()
            // --- Public routes are at the top level ---
            .merge(public_routes)
            .route("/csrf/token", get(csrf_handler::get_csrf_token))
            
            // --- Auth routes require CSRF protection ---
            .nest("/auth", auth_routes.layer(middleware::from_fn(csrf_guard)))
            
            // --- All protected routes are nested and layered with auth ---
            .nest("/", user_protected_routes
                .nest("/organizer", organizer_protected_routes)
                .nest("/admin", admin_protected_routes)
                // The main auth guard is applied here, protecting all nested routes
                .layer(middleware::from_fn_with_state(app_state.clone(), auth_guard))
                // CSRF protection is also applied to all state-changing protected routes
            )
            
            // --- Webhooks are a special case, nested separately ---
            .nest("/webhook", webhook_routes)
    }