use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use laravel::{
    axum::{
        extract::FromRequestParts,
        http::{HeaderMap, header::AUTHORIZATION, request::Parts},
    },
    container::Inject,
};
use serde::Deserialize;
use serde_json::Value;

use crate::api::{ApiError, positive_id};

pub struct Jwt {
    key: DecodingKey,
    validation: Validation,
}

#[derive(Deserialize)]
struct Claims {
    // Keep these untyped until the signature and expiration have been verified.
    sub: Option<Value>,
    username: Option<Value>,
    exp: u64,
}

pub struct Author {
    pub id: i64,
    pub username: String,
}

// A parts extractor runs before the JSON body or route ID is validated.
impl<S: Send + Sync> FromRequestParts<S> for Author {
    type Rejection = laravel::http::Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        use laravel::http::IntoResponse;
        let jwt = Inject::<Jwt>::from_request_parts(parts, state)
            .await
            .map_err(|e| ApiError::from(e).into_response())?;
        jwt.authenticate(&parts.headers)
            .map_err(|e| ApiError::from(e).into_response())
    }
}

pub enum AuthError {
    MissingBearer,
    InvalidToken,
    InvalidPayload,
}

impl Jwt {
    pub fn new(secret: &str) -> jsonwebtoken::errors::Result<Self> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;
        // This API has no audience claim requirement.
        validation.validate_aud = false;
        Ok(Self {
            key: DecodingKey::from_secret(secret.as_bytes())?,
            validation,
        })
    }

    pub fn authenticate(&self, headers: &HeaderMap) -> Result<Author, AuthError> {
        let token = headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(AuthError::MissingBearer)?;

        let claims = decode::<Claims>(token, &self.key, &self.validation)
            .map_err(|_| AuthError::InvalidToken)?
            .claims;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        if claims.exp <= now.as_secs() {
            return Err(AuthError::InvalidToken);
        }

        match (claims.sub, claims.username) {
            (Some(Value::String(sub)), Some(Value::String(username))) => {
                let id = positive_id(&sub).ok_or(AuthError::InvalidPayload)?;
                Ok(Author { id, username })
            }
            _ => Err(AuthError::InvalidPayload),
        }
    }
}
