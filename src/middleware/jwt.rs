use std::env;

use axum::{
    async_trait,
    extract::{FromRequestParts, Request},
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header as JWTHeader, Validation};
use serde::{Deserialize, Serialize};

use crate::{cata_log, meltdown::*, structs::*};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum TokenType {
    #[serde(rename = "access")]
    Access,
    #[serde(rename = "refresh")]
    Refresh,
}

impl Default for TokenType {
    fn default() -> Self {
        TokenType::Access
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum AuthSystem {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "vessel")]
    Vessel,
    #[serde(rename = "tenant")]
    Tenant,
}

impl Default for AuthSystem {
    fn default() -> Self {
        AuthSystem::User
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub jti: String,
    pub iat: usize,
    pub nbf: usize,
    #[serde(default = "default_version")]
    pub ver: u32,
    #[serde(default)]
    pub remember: bool,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub token_type: TokenType,
    #[serde(default)]
    pub auth_system: AuthSystem,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_jti: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_info: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant_name: Option<String>,
}

fn default_version() -> u32 {
    1
}

#[derive(Debug)]
pub struct JWT(pub Claims);

impl JWT {
    pub fn user_id(&self) -> i32 {
        self.0.sub.parse::<i32>().unwrap()
    }

    pub fn is_admin(&self) -> bool {
        self.0.role == "admin"
    }

    pub fn get_role(&self) -> &str {
        &self.0.role
    }

    pub fn get_username(&self) -> &str {
        &self.0.username
    }

    pub fn get_jti(&self) -> &str {
        &self.0.jti
    }

    pub fn get_version(&self) -> u32 {
        self.0.ver
    }

    pub fn get_expiration(&self) -> usize {
        self.0.exp
    }

    pub fn get_issued_at(&self) -> usize {
        self.0.iat
    }

    pub fn is_access_token(&self) -> bool {
        self.0.token_type == TokenType::Access
    }

    pub fn is_refresh_token(&self) -> bool {
        self.0.token_type == TokenType::Refresh
    }

    pub fn get_token_type(&self) -> &TokenType {
        &self.0.token_type
    }

    pub fn get_refresh_jti(&self) -> Option<&String> {
        self.0.refresh_jti.as_ref()
    }

    pub fn get_device_info(&self) -> Option<&String> {
        self.0.device_info.as_ref()
    }

    pub fn get_tenant_name(&self) -> Option<&String> {
        self.0.tenant_name.as_ref()
    }

    pub fn get_auth_system(&self) -> &AuthSystem {
        &self.0.auth_system
    }

    pub fn is_vessel_auth(&self) -> bool {
        self.0.auth_system == AuthSystem::Vessel
    }

    pub fn is_tenant_auth(&self) -> bool {
        self.0.auth_system == AuthSystem::Tenant
    }
}

#[async_trait]
impl<S> FromRequestParts<S> for JWT
where
    S: Send + Sync,
{
    type Rejection = MeltDown;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_request_parts(parts, state)
            .await
            .map_err(|_| MeltDown::new(MeltType::SessionMissing, "Could not extract cookies"))?;

        let token_cookie = jar.get("access_token")
            .ok_or_else(|| {
                let error = MeltDown::new(MeltType::SessionMissing, "No access token in cookies");
                error
            })?;

        let token = token_cookie.value().to_string();

        match validate_token(&token) {
            Ok(claims) => {
                if claims.token_type == TokenType::Refresh {
                    let error = MeltDown::new(MeltType::SessionInvalid, "Refresh token cannot be used for authentication");
                    cata_log!(Warning, error.log_message());
                    return Err(error);
                }

                if claims.sub.parse::<i32>().is_err() {
                    let error = MeltDown::new(MeltType::SessionInvalid, "Invalid user ID format in JWT");
                    cata_log!(Warning, error.log_message());
                    return Err(error);
                }

                if let Some(user_id_cookie) = jar.get("user_id") {
                    let user_id_from_cookie = user_id_cookie.value();
                    let user_id_from_jwt = &claims.sub;
                    if user_id_from_cookie != user_id_from_jwt {
                        let error = MeltDown::new(MeltType::SessionInvalid, format!("JWT/Cookie User ID mismatch: Cookie='{}', JWT='{}'", user_id_from_cookie, user_id_from_jwt));
                        cata_log!(Warning, error.log_message());
                        return Err(error);
                    }
                }

                Ok(JWT(claims))
            }
            Err(e) => {
                let error = MeltDown::from(e);
                cata_log!(Warning, error.log_message());
                Err(error)
            }
        }
    }
}

pub async fn jwt_to_user(jwt_token: &str) -> Result<Users, MeltDown> {
    let claims = validate_token(jwt_token)?;

    let user_id: i32 = claims.sub.parse().map_err(|e| MeltDown::new(MeltType::SessionInvalid, format!("Invalid user ID in JWT: {}", e)))?;

    Users::get_user_by_id(user_id).await
}

pub fn jwt_to_id(jwt: &JWT) -> Result<i32, MeltDown> {
    jwt.0.sub.parse::<i32>().map_err(|e| MeltDown::new(MeltType::SessionInvalid, format!("Invalid user ID in JWT: {}", e)))
}

pub fn validate_token(token: &str) -> Result<Claims, MeltDown> {
    let jwt_secret = env::var("JWT_SECRET").map_err(|_| {
        MeltDown::new(MeltType::ConfigurationError, "JWT_SECRET environment variable not set")
    })?;

    let decoding_key = DecodingKey::from_secret(jwt_secret.as_ref());
    let validation = Validation::default();

    decode::<Claims>(token, &decoding_key, &validation)
        .map(|token_data| token_data.claims)
        .map_err(map_jwt_error)
}

/// Ad-hoc mapping for `jsonwebtoken::errors::Error` (no `From` impl — JWT is
/// being phased out; see SPEC_SESSIONS.md). This lives here until the session
/// rewrite deletes the JWT stack entirely.
fn map_jwt_error(err: jsonwebtoken::errors::Error) -> MeltDown {
    use jsonwebtoken::errors::ErrorKind;

    let (melt_type, message) = match err.kind() {
        ErrorKind::ExpiredSignature => (MeltType::SessionExpired, "JWT token expired"),
        ErrorKind::InvalidToken | ErrorKind::InvalidSignature => {
            (MeltType::SessionInvalid, "Invalid JWT token")
        }
        ErrorKind::InvalidKeyFormat => (MeltType::ConfigurationError, "Invalid JWT key format"),
        ErrorKind::Base64(_) => (MeltType::ConfigurationError, "JWT base64 error"),
        ErrorKind::Json(_) => (MeltType::SerializationFailed, "JWT serialization error"),
        ErrorKind::Utf8(_) => (MeltType::SerializationFailed, "JWT UTF-8 encoding error"),
        _ => (MeltType::ExternalServiceError, "JWT operation failed"),
    };

    MeltDown::new(melt_type, message).with_source(err)
}

pub fn generate_token_pair(user: &crate::structs::auth::users::Users, remember: bool) -> Result<(String, String), MeltDown> {
    let jwt_secret = env::var("JWT_SECRET").map_err(|_| {
        MeltDown::new(MeltType::ConfigurationError, "JWT_SECRET environment variable not set")
    })?;

    let encoding_key = EncodingKey::from_secret(jwt_secret.as_ref());
    let now = Utc::now();
    
    // Generate refresh token first
    let refresh_expiry = if remember {
        now + Duration::days(30)
    } else {
        now + Duration::days(7)
    };

    let refresh_jti = uuid::Uuid::new_v4().to_string();
    
    let refresh_claims = Claims {
        sub: user.id.to_string(),
        username: user.username.clone(),
        role: user.role.clone(),
        exp: refresh_expiry.timestamp() as usize,
        iat: now.timestamp() as usize,
        nbf: now.timestamp() as usize,
        jti: refresh_jti.clone(),
        token_type: TokenType::Refresh,
        auth_system: AuthSystem::User,
        ver: 1,
        remember: remember,
        refresh_jti: None,
        device_info: None,
        tenant_name: None,
    };

    let refresh_token = encode(&JWTHeader::default(), &refresh_claims, &encoding_key)
        .map_err(map_jwt_error)?;

    // Generate access token
    let access_expiry = now + Duration::minutes(30);
    let access_jti = uuid::Uuid::new_v4().to_string();
    
    let access_claims = Claims {
        sub: user.id.to_string(),
        username: user.username.clone(),
        role: user.role.clone(),
        exp: access_expiry.timestamp() as usize,
        iat: now.timestamp() as usize,
        nbf: now.timestamp() as usize,
        jti: access_jti,
        token_type: TokenType::Access,
        auth_system: AuthSystem::User,
        ver: 1,
        remember: false,
        refresh_jti: Some(refresh_jti),
        device_info: None,
        tenant_name: None,
    };

    let access_token = encode(&JWTHeader::default(), &access_claims, &encoding_key)
        .map_err(map_jwt_error)?;

    Ok((access_token, refresh_token))
}
