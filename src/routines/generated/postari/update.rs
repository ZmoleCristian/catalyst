use crate::structs::generated::postari::{PostariPatch, PostariPublic};
use crate::Ctx;

pub async fn run(
    ctx: &Ctx,
    id: i64,
    patch: PostariPatch,
) -> ::std::result::Result<PostariPublic, crate::meltdown::MeltDown> {
    let mut conn = ctx.conn().await?;
    let out = crate::models::generated::postari::update(&mut conn, id, &patch).await?;
    Ok(out.into())
}
