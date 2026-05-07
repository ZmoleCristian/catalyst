use crate::{
    meltdown::*,
    models,
    services::vendored::{session_hooks, time},
    structs::vendored::auth::SessionContext,
    Ctx,
};

pub async fn run(ctx: &Ctx, token: &str) -> Result<SessionContext, MeltDown> {
    let mut conn = ctx.conn().await?;
    let now = time::now_unix();
    let (session, user) = models::vendored::auth::sessions::find_by_token(&mut conn, token, now)
        .await?
        .ok_or_else(|| MeltDown::session_invalid("Session token not recognised or expired"))?;
    let extras = session_hooks::build_session_extras(&user);
    Ok(SessionContext::new(session.id, session.user_id, user.role, token).with_extras(extras))
}
