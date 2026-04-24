use axum::{
    extract::Json,
    http::{header::SET_COOKIE, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Router,
};
use axum_extra::extract::CookieJar;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    cata_log,
    meltdown::*,
    middleware::jwt::{generate_token_pair, validate_token, Claims, TokenType, JWT},
    structs::Users,
};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub remember: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
    pub user: UserInfo,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: i32,
    pub username: String,
    pub email: String,
    pub role: String,
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
}

impl From<Users> for UserInfo {
    fn from(user: Users) -> Self {
        UserInfo {
            id: user.id,
            username: user.username,
            email: user.email.unwrap_or_default(),
            role: user.role,
            active: user.active,
        }
    }
}

async fn login(jar: CookieJar, Json(request): Json<LoginRequest>) -> Result<Response, MeltDown> {
    cata_log!(Info, format!("Login attempt for username: {}", request.username));

    // Validate user credentials
    let user = Users::get_user_by_username(request.username.clone()).await.map_err(|_| MeltDown::invalid_credentials())?;

    if !user.verify_password(request.password).await? {
        cata_log!(Warning, format!("Invalid password for user: {}", request.username));
        return Err(MeltDown::invalid_credentials());
    }

    if !user.active {
        cata_log!(Warning, format!("Inactive user login attempt: {}", request.username));
        return Err(MeltDown::new(MeltType::Unauthorized, "Account is inactive"));
    }

    // Generate JWT tokens
    let remember = request.remember.unwrap_or(false);
    let (access_token, refresh_token) = generate_token_pair(&user, remember)?;

    cata_log!(Info, format!("Successful login for user: {} (ID: {})", user.username, user.id));

    // Create httpOnly cookies
    let access_cookie = format!(
        "access_token={}; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age={}",
        access_token,
        30 * 60 // 30 minutes
    );

    let refresh_max_age = if remember { 30 * 24 * 60 * 60 } else { 7 * 24 * 60 * 60 }; // 30 days or 7 days
    let refresh_cookie = format!("refresh_token={}; HttpOnly; Secure; SameSite=Strict; Path=/auth; Max-Age={}", refresh_token, refresh_max_age);

    let response = LoginResponse {
        success: true,
        message: "Login successful".to_string(),
        user: UserInfo::from(user),
    };

    let mut response = Json(response).into_response();
    response.headers_mut().append(SET_COOKIE, access_cookie.parse().unwrap());
    response.headers_mut().append(SET_COOKIE, refresh_cookie.parse().unwrap());

    Ok(response)
}

async fn refresh(jar: CookieJar) -> Result<Response, MeltDown> {
    let refresh_token = jar.get("refresh_token").ok_or_else(|| MeltDown::missing_token())?.value();

    cata_log!(Debug, "Token refresh attempt");

    // Validate refresh token
    let claims = validate_token(refresh_token)?;

    // Verify it's actually a refresh token
    if claims.token_type != TokenType::Refresh {
        return Err(MeltDown::invalid_token("Not a refresh token"));
    }

    // Get user and generate new access token
    let user_id: i32 = claims.sub.parse().map_err(|_| MeltDown::invalid_token("Invalid user ID in token"))?;

    let user = Users::get_user_by_id(user_id).await?;

    if !user.active {
        return Err(MeltDown::new(MeltType::Unauthorized, "Account is inactive"));
    }

    // Generate new access token
    let (new_access_token, _) = generate_token_pair(&user, false)?;

    cata_log!(Debug, format!("Token refreshed for user: {} (ID: {})", user.username, user.id));

    // Create new access token cookie
    let access_cookie = format!(
        "access_token={}; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age={}",
        new_access_token,
        30 * 60 // 30 minutes
    );

    let response = AuthResponse {
        success: true,
        message: "Token refreshed".to_string(),
    };

    let mut response = Json(response).into_response();
    response.headers_mut().append(SET_COOKIE, access_cookie.parse().unwrap());

    Ok(response)
}

async fn logout(jar: CookieJar) -> Result<Response, MeltDown> {
    cata_log!(Debug, "Logout request");

    // Clear cookies by setting them to expire immediately
    let clear_access = "access_token=; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age=0";
    let clear_refresh = "refresh_token=; HttpOnly; Secure; SameSite=Strict; Path=/auth; Max-Age=0";

    let response = AuthResponse {
        success: true,
        message: "Logged out successfully".to_string(),
    };

    let mut response = Json(response).into_response();
    response.headers_mut().append(SET_COOKIE, clear_access.parse().unwrap());
    response.headers_mut().append(SET_COOKIE, clear_refresh.parse().unwrap());

    Ok(response)
}

async fn me(jar: CookieJar) -> Result<Json<UserInfo>, MeltDown> {
    let access_token = jar.get("access_token").ok_or_else(|| MeltDown::missing_token())?.value();

    let claims = validate_token(access_token)?;

    if claims.token_type != TokenType::Access {
        return Err(MeltDown::invalid_token("Not an access token"));
    }

    let user_id: i32 = claims.sub.parse().map_err(|_| MeltDown::invalid_token("Invalid user ID in token"))?;

    let user = Users::get_user_by_id(user_id).await?;

    if !user.active {
        return Err(MeltDown::new(MeltType::Unauthorized, "Account is inactive"));
    }

    Ok(Json(UserInfo::from(user)))
}

pub fn routes() -> Router {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
        .route("/auth/me", post(me))
}

