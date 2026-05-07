use std::collections::HashMap;
use std::sync::Arc;

use chrono::Datelike;

use crate::{
    cata_log,
    ctx::CtxPool,
    meltdown::*,
    models::{generated::files as files_gen, vendored::files::files as files_model},
    services::vendored::{file_processor, storage},
    structs::{
        generated::files::{File, FileInsertable},
        vendored::{
            files::UploadInput,
            services::file_processor::{FileProcessor, FileProcessorRegistry, ProcessCtx},
        },
    },
    Ctx,
};

pub async fn run(ctx: &Ctx, input: UploadInput) -> Result<File, MeltDown> {
    let owner_id = ctx.require_session_user_id()?;
    let bytes = input.bytes;

    match bytes.is_empty() {
        true => return Err(MeltDown::validation_failed("file is empty")),
        false => {}
    }

    let mime = sniff_mime(&bytes);
    let path = compute_path(owner_id, &mime);

    storage::storage().put(&path, &bytes)?;

    let mut conn = ctx.conn().await?;
    let insertable = FileInsertable {
        owner_id,
        path: path.clone(),
        mime: mime.clone(),
        size: bytes.len() as i64,
    };
    let file = files_gen::create(&mut conn, &insertable).await?;
    drop(conn);

    cata_log!(Info, format!("uploaded file id={} owner_id={} mime={} size={} path={}", file.id, file.owner_id, file.mime, file.size, file.path));

    let registry: &FileProcessorRegistry = file_processor::registry();
    let matches = registry.for_mime(&mime);
    match matches.is_empty() {
        true => {}
        false => spawn_processing(file.clone(), bytes, matches, ctx.pool().clone()),
    }

    Ok(file)
}

fn sniff_mime(bytes: &[u8]) -> String {
    match infer::get(bytes) {
        Some(t) => t.mime_type().to_string(),
        None => "application/octet-stream".to_string(),
    }
}

fn compute_path(owner_id: i64, mime: &str) -> String {
    let now = chrono::Utc::now();
    let ext = ext_for_mime(mime);
    let id = uuid::Uuid::new_v4();
    format!("uploads/{}/{:04}/{:02}/{}.{}", owner_id, now.year(), now.month(), id, ext)
}

fn ext_for_mime(mime: &str) -> &'static str {
    match mime {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "image/avif" => "avif",
        "image/svg+xml" => "svg",
        "application/pdf" => "pdf",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "audio/mpeg" => "mp3",
        "audio/ogg" => "ogg",
        "application/zip" => "zip",
        _other => "bin",
    }
}

fn spawn_processing(file: File, bytes: Vec<u8>, processors: Vec<Arc<dyn FileProcessor>>, pool: CtxPool) {
    tokio::spawn(async move {
        run_processors(file, bytes, processors, pool).await;
    });
}

async fn run_processors(file: File, bytes: Vec<u8>, processors: Vec<Arc<dyn FileProcessor>>, pool: CtxPool) {
    let mut all_variants: HashMap<String, String> = HashMap::new();
    for p in processors.iter() {
        let pctx = ProcessCtx {
            storage: storage::storage(),
            bytes: bytes.clone(),
            file: &file,
        };
        match p.process(&pctx).await {
            Ok(v) => {
                for (k, val) in v {
                    all_variants.insert(k, val);
                }
            }
            Err(e) => {
                cata_log!(Error, format!("file_processor failed for file_id={}: {}", file.id, e));
            }
        }
    }

    match all_variants.is_empty() {
        true => return,
        false => {}
    }

    let json = match serde_json::to_string(&all_variants) {
        Ok(s) => s,
        Err(e) => {
            cata_log!(Error, format!("variants JSON serialize failed for file_id={}: {}", file.id, e));
            return;
        }
    };

    let mut conn = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            cata_log!(Error, format!("variants update: DB conn for file_id={}: {}", file.id, e));
            return;
        }
    };
    match files_model::set_variants(&mut conn, file.id, json).await {
        Ok(updated) => cata_log!(Info, format!("variants persisted for file_id={} count={}", updated.id, all_variants.len())),
        Err(e) => cata_log!(Error, format!("set_variants failed for file_id={}: {}", file.id, e)),
    }
}
