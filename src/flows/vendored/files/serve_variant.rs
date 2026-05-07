use crate::{
    crank::Crank,
    meltdown::MeltDown,
    routines,
    structs::vendored::files::ServeVariantOutput,
    Ctx,
};

pub async fn run(ctx: &Ctx, file_id: i64, variant: String) -> Result<ServeVariantOutput, MeltDown> {
    Crank::none()
        .run(|| routines::vendored::files::serve_variant::run(ctx, file_id, variant.clone()))
        .await
}
