use crate::{
    meltdown::*,
    models::generated::users,
    structs::{vendored::auth::SessionContext, UserPublic},
    Ctx,
};

pub async fn run(ctx: &Ctx, session: &SessionContext) -> Result<UserPublic, MeltDown> {
    let mut conn = ctx.conn().await?;
    let user = users::get(&mut conn, session.user_id).await?;
    Ok(UserPublic::from(user))
}
