use std::collections::HashMap;

use crate::{
    meltdown::*,
    models::vendored::files::files as files_model,
    services::vendored::storage,
    structs::vendored::files::ServeVariantOutput,
    Ctx,
};

pub async fn run(ctx: &Ctx, file_id: i64, variant: String) -> Result<ServeVariantOutput, MeltDown> {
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

    let map: HashMap<String, String> = match serde_json::from_str(&file.variants) {
        Ok(m) => m,
        Err(e) => return Err(MeltDown::new(MeltType::DeserializationFailed, format!("parse file variants: {}", e)).with_source(e)),
    };

    let path = match map.get(&variant) {
        Some(p) => p.clone(),
        None => return Err(MeltDown::not_found("file_variant", variant)),
    };

    let bytes = storage::storage().get(&path)?;
    Ok(ServeVariantOutput { file, variant, path, bytes })
}
