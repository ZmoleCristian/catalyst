use crate::{
    crank::Crank,
    meltdown::MeltDown,
    routines,
    structs::{generated::files::File, vendored::files::UploadInput},
    Ctx,
};

pub async fn run(ctx: &Ctx, input: UploadInput) -> Result<File, MeltDown> {
    Crank::none()
        .run(|| {
            routines::vendored::files::upload::run(
                ctx,
                UploadInput {
                    filename: input.filename.clone(),
                    bytes: input.bytes.clone(),
                },
            )
        })
        .await
}
