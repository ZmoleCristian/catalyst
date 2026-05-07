use crate::{
    crank::Crank,
    meltdown::MeltDown,
    routines,
    structs::{generated::files::File, vendored::files::SetVisibilityInput},
    Ctx,
};

pub async fn run(ctx: &Ctx, input: SetVisibilityInput) -> Result<File, MeltDown> {
    Crank::none()
        .run(|| {
            routines::vendored::files::set_visibility::run(
                ctx,
                SetVisibilityInput {
                    file_id: input.file_id,
                    visibility: input.visibility,
                },
            )
        })
        .await
}
