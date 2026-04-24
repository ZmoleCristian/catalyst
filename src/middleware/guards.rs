use axum::{
    async_trait,
    extract::{FromRequestParts, Request},
    http::{request::Parts, HeaderMap, StatusCode},
};

use crate::{cata_log, meltdown::*, middleware::*, structs::*};


pub struct AdminGuard;

#[async_trait]
impl<S> FromRequestParts<S> for AdminGuard
where
    S: Send + Sync,
{
    type Rejection = MeltDown;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jwt = JWT::from_request_parts(parts, state).await?;
        if jwt.is_admin() {
            Ok(AdminGuard)
        } else {
            let error = MeltDown::new(MeltType::Forbidden, "Insufficient permissions to access admin area");
            Err(error)
        }
    }
}

pub struct UserGuard;

#[async_trait]
impl<S> FromRequestParts<S> for UserGuard
where
    S: Send + Sync,
{
    type Rejection = MeltDown;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let _jwt = JWT::from_request_parts(parts, state).await?;
        Ok(UserGuard)
    }
}

pub struct ApiKeyGuard(pub ApiKeys);

#[async_trait]
impl<S> FromRequestParts<S> for ApiKeyGuard
where
    S: Send + Sync,
{
    type Rejection = MeltDown;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts.headers.get("Authorization").and_then(|h| h.to_str().ok());

        match auth_header {
            Some(value) if value.starts_with("Bearer ") => {
                let token = value.trim_start_matches("Bearer ").trim();

                if token.is_empty() {
                    let error = MeltDown::new(MeltType::Unauthorized, "Empty API key provided");
                    return Err(error);
                }

                match ApiKeys::validate_token(token).await {
                    Ok(api_key) => Ok(ApiKeyGuard(api_key)),
                    Err(_) => {
                        let error = MeltDown::new(MeltType::Forbidden, "Invalid API key");
                        Err(error)
                    }
                }
            }
            _ => {
                let error = MeltDown::new(MeltType::Unauthorized, "Missing Authorization header");
                Err(error)
            }
        }
    }
}

pub struct Referer(pub String);

#[async_trait]
impl<S> FromRequestParts<S> for Referer
where
    S: Send + Sync,
{
    type Rejection = MeltDown;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        match parts.headers.get("Referer").and_then(|h| h.to_str().ok()) {
            Some(referer) => Ok(Referer(referer.to_string())),
            None => {
                let error = MeltDown::new(MeltType::MissingField, "Missing Referer header");
                Err(error)
            }
        }
    }
}
