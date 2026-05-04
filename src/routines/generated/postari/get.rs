use crate::structs::generated::postari::PostariPublic;
use crate::Ctx;

pub async fn run(
    ctx: &Ctx,
    id: i64,
) -> ::std::result::Result<PostariPublic, crate::meltdown::MeltDown> {
    let mut conn = ctx.conn().await?;
    let out = crate::models::generated::postari::get(&mut conn, id).await?;
    Ok(out.into())
}
