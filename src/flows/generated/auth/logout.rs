use crate::{crank::Crank, meltdown::*, routines, structs::vendored::auth::SessionContext, Ctx};

pub async fn run(ctx: &Ctx, session: &SessionContext) -> Result<(), MeltDown> {
    Crank::none().run(|| routines::generated::auth::logout::run(ctx, session)).await
}
