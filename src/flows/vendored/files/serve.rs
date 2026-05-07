use crate::{
    crank::Crank,
    meltdown::MeltDown,
    routines,
    structs::vendored::files::ServeOutput,
    Ctx,
};

pub async fn run(ctx: &Ctx, file_id: i64) -> Result<ServeOutput, MeltDown> {
    Crank::none()
        .run(|| routines::vendored::files::serve::run(ctx, file_id))
        .await
}
