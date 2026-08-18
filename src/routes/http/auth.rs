use axum::{
    extract::{rejection::JsonRejection, Extension, Json},
    http::StatusCode,
    routing::{get, post},
    Router,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};

use crate::{
    bootstrap::cfg,
    cata_log,
    meltdown::*,
    routines::auth,
    services::vendored::middleware::rate_limit::with_auth_rate_limit,
    structs::{
        auth::{LoginBody, LoginInput, RegisterBody, RegisterInput},
        vendored::auth::SessionContext,
    },
    Ctx,
};

fn session_cookie_path() -> String {
    let conf = cfg();
    match conf.base_path().is_empty() {
        true => "/".to_string(),
        false => conf.base_path().to_string(),
    }
}

fn build_session_cookie(token: String) -> Cookie<'static> {
    Cookie::build((cfg().auth.session_cookie_name.clone(), token))
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Lax)
        .path(session_cookie_path())
        .build()
}

async fn register_handler(cookies: CookieJar, Extension(ctx): Extension<Ctx>, body: Result<Json<RegisterBody>, JsonRejection>) -> Result<(CookieJar, Json<SessionContext>), MeltDown> {
    let Json(body) = body?;
    cata_log!(Info, format!("Register attempt for email: {}", body.email));
    let output = auth::register::run(
        &ctx,
        RegisterInput {
            email: body.email,
            password: body.password,
            first_name: body.first_name,
            last_name: body.last_name,
        },
    )
    .await?;
    let updated = cookies.add(build_session_cookie(output.token.clone()));
    Ok((updated, Json(output.session)))
}

async fn login_handler(cookies: CookieJar, Extension(ctx): Extension<Ctx>, body: Result<Json<LoginBody>, JsonRejection>) -> Result<(CookieJar, Json<SessionContext>), MeltDown> {
    let Json(body) = body?;
    cata_log!(Info, format!("Login attempt for email: {}", body.email));
    let output = auth::login::run(
        &ctx,
        LoginInput {
            email: body.email,
            password: body.password,
        },
    )
    .await?;
    let updated = cookies.add(build_session_cookie(output.token.clone()));
    Ok((updated, Json(output.session)))
}

async fn logout_handler(cookies: CookieJar, Extension(ctx): Extension<Ctx>) -> Result<(CookieJar, StatusCode), MeltDown> {
    let session = ctx.require_session()?;
    auth::logout::run(&ctx, session).await?;
    let updated = cookies.remove(Cookie::build((cfg().auth.session_cookie_name.clone(), String::new())).secure(true).path(session_cookie_path()).build());
    Ok((updated, StatusCode::NO_CONTENT))
}

async fn me_handler(Extension(ctx): Extension<Ctx>) -> Result<Json<SessionContext>, MeltDown> {
    let session = ctx.require_session()?;
    Ok(Json(session.clone()))
}

pub fn router() -> Router<Ctx> {
    let throttled = with_auth_rate_limit(Router::new().route("/auth/register", post(register_handler)).route("/auth/login", post(login_handler)));
    throttled.route("/auth/logout", post(logout_handler)).route("/auth/me", get(me_handler))
}
