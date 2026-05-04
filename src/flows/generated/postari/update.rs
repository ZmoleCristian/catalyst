use crate::crank::Crank;
use crate::meltdown::MeltDown;
use crate::routines;
use crate::structs::generated::postari::*;
use crate::Ctx;

pub async fn run(ctx: &Ctx, id: i64, patch: PostariPatch) -> Result<PostariPublic, MeltDown> {
    ctx.require_session()?;
    let out = Crank::none().run(|| routines::generated::postari::update::run(ctx, id, patch.clone())).await?;
    ctx.publish("postari:list", &out);
    ctx.publish(&format!("postari:row:{}", out.id), &out);
    Ok(out)
}
