use crate::{
    crank::Crank,
    meltdown::MeltDown,
    routines,
    structs::generated::files::File,
    Ctx,
};

pub async fn run(ctx: &Ctx, file_id: i64) -> Result<File, MeltDown> {
    Crank::none()
        .run(|| routines::vendored::files::delete::run(ctx, file_id))
        .await
}
