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
    flows::generated::auth,
    meltdown::*,
    structs::{
        generated::auth::{LoginBody, RegisterBody},
        vendored::auth::SessionContext,
    },
    transport::http::vendored::middleware::rate_limit::with_auth_rate_limit,
    Ctx,
};

fn build_session_cookie(token: String) -> Cookie<'static> {
    Cookie::build((cfg().auth.session_cookie_name.clone(), token)).http_only(true).same_site(SameSite::Lax).path("/").build()
}

async fn register_handler(cookies: CookieJar, Extension(ctx): Extension<Ctx>, body: Result<Json<RegisterBody>, JsonRejection>) -> Result<(CookieJar, Json<SessionContext>), MeltDown> {
    let Json(body) = body?;
    cata_log!(Info, format!("Register attempt for email: {}", body.email));
    let output = auth::register::run(
        &ctx,
        auth::register::RegisterInput {
            email: body.email,
            password: body.password,
            first_name: body.first_name,
            last_name: body.last_name,
            phone: body.phone,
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
        auth::login::LoginInput {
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
    let updated = cookies.remove(Cookie::from(cfg().auth.session_cookie_name.clone()));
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
