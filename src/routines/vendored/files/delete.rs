use crate::{
    cata_log,
    meltdown::*,
    models::vendored::files::files as files_model,
    services::vendored::storage,
    structs::vendored::file_rows::File,
    Ctx,
};

pub async fn run(ctx: &Ctx, file_id: i64) -> Result<File, MeltDown> {
    let mut conn = ctx.conn().await?;
    let file = match files_model::find_by_id_active(&mut conn, file_id).await? {
        Some(f) => f,
        None => return Err(MeltDown::not_found("files", file_id.to_string())),
    };

    match super::access::is_owner_or_admin(&file, ctx) {
        true => {}
        false => return Err(MeltDown::insufficient_permissions()),
    }

    let original_path = file.path.clone();
    let updated = files_model::soft_delete(&mut conn, file.id).await?;
    drop(conn);

    match storage::storage().delete(&original_path) {
        Ok(()) => cata_log!(Info, format!("file id={} blob deleted at path={}", updated.id, original_path)),
        Err(e) => cata_log!(Warning, format!("file id={} blob delete failed at path={}: {}", updated.id, original_path, e)),
    }

    Ok(updated)
}
