use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::HeaderMap;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::Config;
use crate::error::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub username: String,
    pub exp: usize,
}

pub fn create_token(user_id: Uuid, username: &str, config: &Config) -> Result<String, AppError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs() as usize;

    let claims = Claims {
        sub: user_id.to_string(),
        username: username.to_string(),
        exp: now + config.jwt_expires_in as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| {
        tracing::error!("JWT encode error: {:?}", e);
        AppError::Internal("Failed to create token".into())
    })
}

pub fn validate_token(token: &str, config: &Config) -> Result<Claims, AppError> {
    let mut validation = Validation::default();
    validation.validate_exp = true;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &validation,
    )
    .map(|d| d.claims)
    .map_err(|_| AppError::Unauthorized("Invalid authentication token".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn test_config() -> Config {
        Config {
            stage: "test".into(),
            port: 3000,
            database_url: "postgresql://localhost/test".into(),
            jwt_secret: "test-secret".into(),
            jwt_expires_in: 3600,
        }
    }

    #[test]
    fn create_and_validate_token() {
        let config = test_config();
        let user_id = Uuid::new_v4();
        let token = create_token(user_id, "testuser", &config).unwrap();
        let claims = validate_token(&token, &config).unwrap();
        assert_eq!(claims.username, "testuser");
        assert_eq!(claims.sub, user_id.to_string());
    }

    #[test]
    fn validate_token_rejects_bad_token() {
        let config = test_config();
        let result = validate_token("bad.token.here", &config);
        assert!(result.is_err());
    }

    #[test]
    fn extract_user_from_valid_header() {
        let config = test_config();
        let user_id = Uuid::new_v4();
        let token = create_token(user_id, "testuser", &config).unwrap();

        let mut headers = HeaderMap::new();
        headers.insert("Authorization", format!("Bearer {}", token).parse().unwrap());

        let result = extract_user_from_headers(&headers, &config).unwrap();
        assert_eq!(result.0, user_id);
        assert_eq!(result.1, "testuser");
    }

    #[test]
    fn extract_user_rejects_missing_header() {
        let config = test_config();
        let headers = HeaderMap::new();
        let result = extract_user_from_headers(&headers, &config);
        assert!(result.is_err());
    }
}

pub fn extract_user_from_headers(
    headers: &HeaderMap,
    config: &Config,
) -> Result<(Uuid, String), AppError> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing authorization header".into()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Unauthorized("Invalid authorization format".into()))?;

    let claims = validate_token(token, config)?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid token payload".into()))?;

    Ok((user_id, claims.username))
}
