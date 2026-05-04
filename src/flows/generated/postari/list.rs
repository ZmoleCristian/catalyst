use crate::crank::Crank;
use crate::meltdown::MeltDown;
use crate::routines;
use crate::structs::generated::postari::*;
use crate::Ctx;

pub async fn run(ctx: &Ctx, query: crate::structs::list_query::ListQuery) -> Result<crate::structs::list_query::ListResponse<PostariPublic>, MeltDown> {
    ctx.require_session()?;
    Crank::none().run(|| routines::generated::postari::list::run(ctx, query.clone())).await
}
