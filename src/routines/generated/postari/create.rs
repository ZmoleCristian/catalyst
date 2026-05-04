use crate::structs::generated::postari::{PostariInsertable, PostariPublic};
use crate::Ctx;

pub async fn run(
    ctx: &Ctx,
    input: PostariInsertable,
) -> ::std::result::Result<PostariPublic, crate::meltdown::MeltDown> {
    let mut conn = ctx.conn().await?;
    let out = crate::models::generated::postari::create(&mut conn, &input).await?;
    Ok(out.into())
}
