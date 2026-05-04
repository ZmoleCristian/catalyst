use crate::Ctx;

pub async fn run(
    ctx: &Ctx,
    id: i64,
) -> ::std::result::Result<(), crate::meltdown::MeltDown> {
    let mut conn = ctx.conn().await?;
    crate::models::generated::postari::delete(&mut conn, id).await?;
    Ok(())
}
