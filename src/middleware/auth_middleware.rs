use axum::{extract::Request, http::header::AUTHORIZATION, middleware::Next, response::Response};
use axum_extra::extract::CookieJar;
use chrono::Utc;

use crate::{
    cata_log,
    meltdown::*,
    models::sessions,
    structs::{Session, Users},
};

/// Cookie name used by the web transport. Checked after the `Authorization` header.
pub const SESSION_COOKIE: &str = "cb_session";

/// Authenticated session context attached to the request by [`session_auth_middleware`].
/// Downstream handlers read it from `Extension<SessionContext>`.
#[derive(Debug, Clone)]
pub struct SessionContext {
    pub session_id: i32,
    pub user: Users,
}

impl SessionContext {
    pub fn is_admin(&self) -> bool {
        self.user.role == "admin"
    }

    pub fn has_role(&self, role: &str) -> bool {
        self.user.role == role
    }
}

/// Pull the raw token off the request.
/// Preference order per SPEC_SESSIONS: `Authorization: Bearer <token>` header, then `cb_session` cookie.
fn extract_token(request: &Request) -> Option<String> {
    if let Some(value) = request.headers().get(AUTHORIZATION) {
        if let Ok(header) = value.to_str() {
            if let Some(token) = header.strip_prefix("Bearer ") {
                let token = token.trim();
                if !token.is_empty() {
                    return Some(token.to_string());
                }
            }
        }
    }

    let jar = CookieJar::from_headers(request.headers());
    jar.get(SESSION_COOKIE).map(|c| c.value().to_string())
}

async fn authenticate(raw_token: &str) -> Result<SessionContext, MeltDown> {
    let session: Session = sessions::find_by_token(raw_token)
        .await?
        .ok_or_else(|| MeltDown::session_invalid("Session token not recognised"))?;

    if session.revoked {
        return Err(MeltDown::session_invalid("Session revoked"));
    }

    let now = Utc::now().timestamp();
    if session.expires_at < now {
        return Err(MeltDown::session_expired());
    }

    let sid = session.id;
    tokio::spawn(async move {
        if let Err(e) = sessions::touch_last_seen(sid).await {
            cata_log!(Debug, format!("touch_last_seen({}) failed: {}", sid, e.log_message()));
        }
    });

    let user = Users::get_user_by_id(session.user_id).await.map_err(|e| {
        cata_log!(Warning, format!("Session {} refers to missing user {}: {}", session.id, session.user_id, e.log_message()));
        MeltDown::session_invalid("Session user no longer exists")
    })?;

    if !user.active {
        cata_log!(Warning, format!("Inactive user attempted access: {} (ID: {})", user.username, user.id));
        return Err(MeltDown::new(MeltType::Unauthorized, "Account is inactive"));
    }

    Ok(SessionContext { session_id: session.id, user })
}

/// Session authentication middleware for protected routes.
/// Accepts either `Authorization: Bearer <token>` (API/mobile) or the `cb_session` cookie (web).
/// On success, attaches a [`SessionContext`] to request extensions.
pub async fn session_auth_middleware(mut request: Request, next: Next) -> Result<Response, MeltDown> {
    let raw_token = extract_token(&request).ok_or_else(|| {
        cata_log!(Debug, "Missing session token (no Authorization header, no cb_session cookie)");
        MeltDown::session_missing()
    })?;

    let ctx = authenticate(&raw_token).await?;
    cata_log!(Debug, format!("Authenticated user: {} (ID: {})", ctx.user.username, ctx.user.id));
    request.extensions_mut().insert(ctx);

    Ok(next.run(request).await)
}

/// Admin-only variant: validates the session, then enforces `role == "admin"`.
pub async fn admin_auth_middleware(mut request: Request, next: Next) -> Result<Response, MeltDown> {
    let raw_token = extract_token(&request).ok_or_else(|| {
        cata_log!(Debug, "Missing session token for admin route");
        MeltDown::session_missing()
    })?;

    let ctx = authenticate(&raw_token).await?;

    if !ctx.is_admin() {
        cata_log!(Warning, format!("Non-admin user attempted admin access: {} (ID: {})", ctx.user.username, ctx.user.id));
        return Err(MeltDown::new(MeltType::Forbidden, "Admin access required"));
    }

    cata_log!(Debug, format!("Authenticated admin user: {} (ID: {})", ctx.user.username, ctx.user.id));
    request.extensions_mut().insert(ctx);

    Ok(next.run(request).await)
}
