use crate::{
    cata_log,
    meltdown::*,
    models::vendored::files::files as files_model,
    structs::{vendored::file_rows::File, vendored::files::SetVisibilityInput},
    Ctx,
};

pub async fn run(ctx: &Ctx, input: SetVisibilityInput) -> Result<File, MeltDown> {
    let mut conn = ctx.conn().await?;
    let file = match files_model::find_by_id_active(&mut conn, input.file_id).await? {
        Some(f) => f,
        None => return Err(MeltDown::not_found("files", input.file_id.to_string())),
    };

    match super::access::is_owner_or_admin(&file, ctx) {
        true => {}
        false => return Err(MeltDown::insufficient_permissions()),
    }

    let updated = files_model::set_visibility(&mut conn, file.id, input.visibility).await?;
    cata_log!(Info, format!("file id={} visibility set to {:?}", updated.id, updated.visibility));
    Ok(updated)
}
