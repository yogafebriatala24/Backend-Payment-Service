use serde::{Deserialize, Serialize};
use chrono::{Utc, Duration};
use jsonwebtoken::{encode, decode, Header, EncodingKey, DecodingKey, Validation};

use crate::models::user::UserRole;

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub role: UserRole,
    pub exp: usize,
}

impl Claims {
    pub fn new(username: String, role: UserRole, secret: &[u8]) -> Result<String, jsonwebtoken::errors::Error> {
        let expiration = Utc::now() + Duration::hours(24);
        let claims = Claims {
            sub: username,
            role,
            exp: expiration.timestamp() as usize,
        };
        encode(&Header::default(), &claims, &EncodingKey::from_secret(secret))
    }

    pub fn verify(token: &str, secret: &[u8]) -> Result<Claims, jsonwebtoken::errors::Error> {
        decode::<Claims>(token, &DecodingKey::from_secret(secret), &Validation::default())
            .map(|data| data.claims)
    }
}
