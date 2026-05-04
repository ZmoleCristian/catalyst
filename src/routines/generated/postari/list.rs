use crate::structs::generated::postari::PostariPublic;
use crate::Ctx;

pub async fn run(
    ctx: &Ctx,
    query: crate::structs::list_query::ListQuery,
) -> ::std::result::Result<
    crate::structs::list_query::ListResponse<PostariPublic>,
    crate::meltdown::MeltDown,
> {
    let mut conn = ctx.conn().await?;
    let out = crate::models::generated::postari::list(&mut conn, &query).await?;
    Ok(out.map(|row| row.into()))
}
