use std::collections::HashMap;

use num_traits::{float, Float};
use rust_decimal::Decimal;
use stripe::{
    Client, CreateCustomer, CreatePaymentIntent, CreatePrice, CreateProduct, CreateSetupIntent, Currency, Customer, CustomerId, PaymentIntent, PaymentIntentCaptureMethod, PaymentIntentId, PaymentIntentSetupFutureUsage, PaymentMethodType, Price, Product, SetupIntent, UpdatePrice, UpdateProduct
};
use crate::{config::CONFIG, errors::AppError, models::organizer_profile::OnboardingPayload};
use rust_decimal::prelude::*;
#[derive(Clone)]
pub struct StripeClient {
    pub client: Client,
}
use serde_json::Value;

// Client doesn't implement Debug in the crate, so implement Debug manually.
impl std::fmt::Debug for StripeClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // don't attempt to print internal client (secret keys). keep it minimal.
        f.debug_struct("StripeClient").field("client", &"<stripe::Client>").finish()
    }
}

impl StripeClient {
    pub fn new() -> Self {
        StripeClient {
            client: Client::new(&CONFIG.stripe_secret_key),
        }
    }
    pub async fn create_connect_account_detailed(
        &self,
        payload: &OnboardingPayload,
    ) -> Result<stripe::Account, AppError> {
        let country = &payload.company.address.country.clone();
        let email = &payload.representative.email.clone();
        // Build the parameters for Stripe account creation
        let params = stripe::CreateAccount {
            type_: Some(stripe::AccountType::Express),
            country: Some(&country),
            email: Some(&email),
            capabilities: None,
            ..Default::default()
        };

        stripe::Account::create(&self.client, params)
            .await
            .map_err(AppError::from)
    }


    pub async fn create_product_and_price(
        &self,
        stripe_connect_account_id: &str,
        product_name: &str,
        price_amount: Decimal,
        currency: &str,
    ) -> Result<(Product, Price), AppError> {
    

        let product_params = CreateProduct::new(product_name);
        let product = Product::create(&self.client, product_params)
            .await
            .map_err(AppError::from)?;

        // 3) Convert price (Decimal) -> integer cents
            let amount_in_cents = (price_amount * Decimal::from(100u32))
            .to_i64()
            .ok_or_else(|| AppError::InternalServerError("Failed to convert price to cents".to_string()))?;

        // 4) Parse currency string into the Currency enum
        let currency_enum: Currency = currency
            .parse()
            .map_err(|_| AppError::Stripe(stripe::StripeError::Timeout))?;

        // 5) Create the Price -- use CreatePrice::new(Currency)
        //    then set the product via IdOrCreate::Id(&product.id) and unit_amount.
        let mut price_params = CreatePrice::new(currency_enum);
        // Link price to the product we just created. CreatePrice.product expects IdOrCreate<'_>
        price_params.product = Some(stripe::IdOrCreate::Id(&product.id));
        price_params.unit_amount = Some(amount_in_cents);
        // optionally set metadata/nickname/etc:
        // price_params.metadata = Some([("event_id".to_string(), event_id_string)].iter().cloned().collect());

        let price = Price::create(&self.client, price_params)
            .await
            .map_err(AppError::from)?;

        Ok((product, price))
    }




       /// Updates a Stripe Product and creates a new Price for it using raw reqwest.
    pub async fn update_product_and_price(
        &self,
        stripe_connect_account_id: &str,
        product_id: &str, // --- THE FIX: Use &str ---
        old_price_id: &str, // --- THE FIX: Use &str ---
        new_product_name: &str,
        new_price_amount: Decimal,
        currency: &str,
    ) -> Result<Value, AppError> {
        let client = reqwest::Client::new();
        let auth_header = format!("Bearer {}", CONFIG.stripe_secret_key);

        // 1. Update product name
        let product_form = [("name", new_product_name)];
        client
            .post(&format!("https://api.stripe.com/v1/products/{}", product_id))
            .header("Authorization", &auth_header)
            .header("Stripe-Account", stripe_connect_account_id)
            .form(&product_form)
            .send().await?.error_for_status()?; // Simplified error handling

        // 2. Archive old price
        let price_form = [("active", "false")];
        client
            .post(&format!("https://api.stripe.com/v1/prices/{}", old_price_id))
            .header("Authorization", &auth_header)
            .header("Stripe-Account", stripe_connect_account_id)
            .form(&price_form)
            .send().await?.error_for_status()?;

        // 3. Create new price
        let amount_in_cents = (new_price_amount * Decimal::from(100u32)).to_i64()
            .ok_or_else(|| AppError::InternalServerError("Failed to convert price to cents".to_string()))?;

        let new_price_form = [
            ("product", product_id),
            ("unit_amount", &amount_in_cents.to_string()),
            ("currency", currency),
        ];

        let new_price: Value = client
            .post("https://api.stripe.com/v1/prices")
            .header("Authorization", &auth_header)
            .header("Stripe-Account", stripe_connect_account_id)
            .form(&new_price_form)
            .send().await?.error_for_status()?
            .json().await?;

        Ok(new_price)
    }
    

    /// Archives a Stripe Product
    pub async fn archive_product(
        &self,
        stripe_connect_account_id: &str,
        product_id: &str,
    ) -> Result<(), AppError> {
        let client = reqwest::Client::new();
        let auth_header = format!("Bearer {}", CONFIG.stripe_secret_key);

        let mut form = vec![("active", "false".to_string())];

        client
            .post(&format!("https://api.stripe.com/v1/products/{}", product_id))
            .header("Authorization", &auth_header)
            .header("Stripe-Account", stripe_connect_account_id)
            .form(&form)
            .send()
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))?
            .error_for_status()
            .map_err(|e| AppError::StripeError(e.to_string()))?;

        Ok(())
    }

    /// Create a PaymentIntent. `amount` is in the smallest currency unit (e.g. cents).
    /// Accept a `Currency` enum for correctness (you can parse from &str if needed).
    pub async fn create_payment_intent(
        &self,
        amount: i64,
        currency: Currency,
        customer_id: Option<CustomerId>, // pass `Some(customer_id.clone())` if you have one
    ) -> Result<PaymentIntent, AppError> {
        // CreatePaymentIntent::new exists and takes (amount, Currency).
        let mut params = CreatePaymentIntent::new(amount, currency);

        // attach customer if provided
        params.customer = customer_id;

        // If you want to save the payment method for later off-session usage:
        // params.setup_future_usage = Some(PaymentIntentSetupFutureUsage::OffSession);

        PaymentIntent::create(&self.client, params)
            .await
            .map_err(AppError::from)
    }

    /// Create a Customer
    pub async fn create_customer(&self, email: &str, name: &str) -> Result<Customer, AppError> {
        let mut params = CreateCustomer::new();
        params.email = Some(email);
        params.name = Some(name);

        Customer::create(&self.client, params)
            .await
            .map_err(AppError::from)
    }

    /// Retrieve PaymentIntent
    pub async fn retrieve_payment_intent(
        &self,
        id: &PaymentIntentId,
    ) -> Result<PaymentIntent, AppError> {
        PaymentIntent::retrieve(&self.client, id, &[])
            .await
            .map_err(AppError::from)
    }

    /// Create a SetupIntent (better to accept a CustomerId directly)
    pub async fn create_setup_intent(&self, customer_id: &CustomerId) -> Result<SetupIntent, AppError> {
        // Build params (struct fields follow the Stripe API)
        let mut params = CreateSetupIntent { ..Default::default() };
        params.customer = Some(customer_id.clone());
        params.payment_method_types = Some(vec!["card".to_string()]);


        SetupIntent::create(&self.client, params)
            .await
            .map_err(AppError::from)
    }
    /// Creates a Stripe PaymentIntent using a "Direct Charge" on a connected account.
    /// This is the standard flow for marketplaces where the platform takes a fee.
    pub async fn create_connected_payment_intent(
        &self,
        amount_in_cents: i64,
        currency: &str,
        stripe_connect_account_id: &str, // The organizer's `acct_...` ID
        platform_fee_in_cents: i64,
        order_id: &str, // Your internal order ID for metadata
    ) -> Result<(String, String), AppError> {
        let client = reqwest::Client::new();
        let auth_header = format!("Bearer {}", CONFIG.stripe_secret_key);

        // 1. Build the form parameters for the Payment Intent.
        //    This is more complex than a simple key-value vec because of nested objects.
        let mut form_params = HashMap::new();
        form_params.insert("amount", amount_in_cents.to_string());
        form_params.insert("currency", currency.to_string());
        // This is the fee your platform takes from the transaction.
        form_params.insert("application_fee_amount", platform_fee_in_cents.to_string());
        // Add your internal order ID to the Stripe metadata for easy reconciliation.
        form_params.insert("metadata[order_id]", order_id.to_string());
        // The payment method types your checkout supports.
        form_params.insert("payment_method_types[0]", "card".to_string());

        // 2. Make the API call using `reqwest`.
        //    The `Stripe-Account` header is the key that tells Stripe to create this
        //    payment on the connected account.
        let response: Value = client
            .post("https://api.stripe.com/v1/payment_intents")
            .header("Authorization", auth_header)
            .header("Stripe-Account", stripe_connect_account_id)
            .form(&form_params)
            .send()
            .await?
            .error_for_status()? // This will turn 4xx/5xx responses into an Err
            .json()
            .await?;

        // 3. Extract the Payment Intent ID and the client_secret from the JSON response.
        let pi_id = response["id"].as_str()
            .ok_or_else(|| AppError::InternalServerError("Stripe response missing PaymentIntent ID".to_string()))?
            .to_string();
            
        let client_secret = response["client_secret"].as_str()
            .ok_or_else(|| AppError::InternalServerError("Stripe response missing client_secret".to_string()))?
            .to_string();

        Ok((pi_id, client_secret))
    }
}
