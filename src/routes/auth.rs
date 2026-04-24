use axum::{
    extract::{Extension, Json},
    http::{header::SET_COOKIE, HeaderValue},
    response::{IntoResponse, Response},
    routing::post,
    Router,
};
use axum_extra::extract::CookieJar;
use chrono::{TimeZone, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    cata_log,
    meltdown::*,
    middleware::auth_middleware::{SessionContext, SESSION_COOKIE},
    models::sessions,
    structs::Users,
};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub remember: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
    pub token: String,
    pub expires_at: String,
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

/// Decide whether to mark the cookie `Secure`.
/// Defaults to true; apps can opt out by setting `SESSION_COOKIE_SECURE=false`
/// (useful for local HTTP development).
fn secure_cookie() -> bool {
    !matches!(
        std::env::var("SESSION_COOKIE_SECURE").unwrap_or_else(|_| "true".to_string()).to_ascii_lowercase().as_str(),
        "0" | "false" | "no" | "off"
    )
}

fn build_session_cookie(token: &str, max_age_seconds: i64) -> String {
    let flags = if secure_cookie() {
        "HttpOnly; Secure; SameSite=Lax"
    } else {
        "HttpOnly; SameSite=Lax"
    };
    format!(
        "{name}={value}; {flags}; Path=/; Max-Age={max_age}",
        name = SESSION_COOKIE,
        value = token,
        flags = flags,
        max_age = max_age_seconds.max(0),
    )
}

fn build_cleared_cookie() -> String {
    let flags = if secure_cookie() {
        "HttpOnly; Secure; SameSite=Lax"
    } else {
        "HttpOnly; SameSite=Lax"
    };
    format!("{name}=; {flags}; Path=/; Max-Age=0", name = SESSION_COOKIE, flags = flags)
}

async fn login(jar: CookieJar, Json(request): Json<LoginRequest>) -> Result<Response, MeltDown> {
    cata_log!(Info, format!("Login attempt for username: {}", request.username));

    let user = Users::get_user_by_username(request.username.clone()).await.map_err(|_| MeltDown::auth_rejected())?;

    if !user.verify_password(request.password).await? {
        cata_log!(Warning, format!("Invalid password for user: {}", request.username));
        return Err(MeltDown::auth_rejected());
    }

    if !user.active {
        cata_log!(Warning, format!("Inactive user login attempt: {}", request.username));
        return Err(MeltDown::new(MeltType::Unauthorized, "Account is inactive"));
    }

    let (session, raw_token) = sessions::create_session(user.id, None, None).await?;

    cata_log!(Info, format!("Issued session {} for user {} (ID: {})", session.id, user.username, user.id));

    let max_age = (session.expires_at - Utc::now().timestamp()).max(0);
    let cookie = build_session_cookie(&raw_token, max_age);

    let expires_at_iso = Utc
        .timestamp_opt(session.expires_at, 0)
        .single()
        .map(|dt| dt.to_rfc3339())
        .unwrap_or_default();

    let body = LoginResponse {
        success: true,
        message: "Login successful".to_string(),
        token: raw_token,
        expires_at: expires_at_iso,
        user: UserInfo::from(user),
    };

    let _ = jar;
    let mut response = Json(body).into_response();
    response
        .headers_mut()
        .append(SET_COOKIE, HeaderValue::from_str(&cookie).map_err(|e| MeltDown::new(MeltType::Unexpected("set_cookie".into()), format!("invalid Set-Cookie header: {}", e)))?);

    Ok(response)
}

async fn logout(ctx: Option<Extension<SessionContext>>) -> Result<Response, MeltDown> {
    cata_log!(Debug, "Logout request");

    if let Some(Extension(ctx)) = ctx {
        if let Err(e) = sessions::revoke(ctx.session_id).await {
            cata_log!(Warning, format!("Failed to revoke session {}: {}", ctx.session_id, e.log_message()));
        }
    }

    let clear_cookie = build_cleared_cookie();

    let body = AuthResponse {
        success: true,
        message: "Logged out successfully".to_string(),
    };

    let mut response = Json(body).into_response();
    response
        .headers_mut()
        .append(SET_COOKIE, HeaderValue::from_str(&clear_cookie).map_err(|e| MeltDown::new(MeltType::Unexpected("set_cookie".into()), format!("invalid Set-Cookie header: {}", e)))?);

    Ok(response)
}

async fn me(Extension(ctx): Extension<SessionContext>) -> Json<UserInfo> {
    Json(UserInfo::from(ctx.user))
}

pub fn routes() -> Router {
    use axum::middleware::from_fn;

    use crate::middleware::auth_middleware::session_auth_middleware;

    let public = Router::new().route("/auth/login", post(login));

    let protected = Router::new()
        .route("/auth/logout", post(logout))
        .route("/auth/me", post(me))
        .layer(from_fn(session_auth_middleware));

    public.merge(protected)
}
