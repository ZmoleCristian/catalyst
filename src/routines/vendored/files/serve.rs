use crate::{
    meltdown::*,
    models::vendored::files::files as files_model,
    services::vendored::storage,
    structs::vendored::files::ServeOutput,
    Ctx,
};

pub async fn run(ctx: &Ctx, file_id: i64) -> Result<ServeOutput, MeltDown> {
    let mut conn = ctx.conn().await?;
    let file = match files_model::find_by_id_active(&mut conn, file_id).await? {
        Some(f) => f,
        None => return Err(MeltDown::not_found("files", file_id.to_string())),
    };
    drop(conn);

    match super::access::is_visible_to(&file, ctx) {
        true => {}
        false => return Err(MeltDown::insufficient_permissions()),
    }

    let bytes = storage::storage().get(&file.path)?;
    Ok(ServeOutput { file, bytes })
}
