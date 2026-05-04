use crate::crank::Crank;
use crate::meltdown::MeltDown;
use crate::routines;
use crate::Ctx;

pub async fn run(ctx: &Ctx, id: i64) -> Result<(), MeltDown> {
    ctx.require_session()?;
    Crank::none().run(|| routines::generated::postari::delete::run(ctx, id)).await?;
    ctx.publish("postari:list", &id);
    ctx.publish(&format!("postari:row:{}", id), &id);
    Ok(())
}
