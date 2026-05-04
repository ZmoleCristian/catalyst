use crate::crank::Crank;
use crate::meltdown::MeltDown;
use crate::routines;
use crate::structs::generated::postari::*;
use crate::Ctx;

pub async fn run(ctx: &Ctx, id: i64) -> Result<PostariPublic, MeltDown> {
    ctx.require_session()?;
    Crank::none().run(|| routines::generated::postari::get::run(ctx, id)).await
}
