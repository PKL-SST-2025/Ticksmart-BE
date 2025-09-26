// File: src/utils/jwt.rs

use crate::config::CONFIG;
use crate::errors::AppError;
use crate::models::TokenClaims;
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};

/// Creates a new JWT with the user/admin ID and their role.
pub fn create_jwt(id: i32, role: &str) -> Result<String, AppError> {
    let expiration = Utc::now()
        .checked_add_signed(chrono::Duration::hours(CONFIG.jwt_expiration_hours))
        .expect("valid timestamp")
        .timestamp();

    // --- THIS IS THE KEY ---
    // We create the claims using the exact TokenClaims struct.
    let claims = TokenClaims {
        sub: id.to_string(),
        role: role.to_string(),
        exp: expiration as usize,
    };

    // Encode the token.
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(CONFIG.jwt_secret.as_ref()),
    )
    .map_err(|_| AppError::JwtCreationError)
}

/// Decodes a JWT and returns the claims if valid.
pub fn decode_jwt(token: &str) -> Result<TokenClaims, AppError> {
    decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(CONFIG.jwt_secret.as_ref()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|e| {
        tracing::warn!("Invalid token provided: {}", e);
        AppError::AuthFailInvalidToken
    })
}