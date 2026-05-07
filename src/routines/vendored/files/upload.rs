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
            services::file_processor::{FileProcessor, ProcessCtx},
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

    let sniffed_mime = sniff_mime(&bytes);
    let mut matches = file_processor::registry().for_mime(&sniffed_mime);
    let processor = matches.drain(..).next();

    let canonical_mime: String;
    let canonical_ext: &'static str;
    let path: String;
    let initial_size: i64;
    match &processor {
        Some(p) => {
            canonical_mime = p.canonical_mime().to_string();
            canonical_ext = p.canonical_ext();
            path = compute_path(owner_id, canonical_ext);
            initial_size = 0;
        }
        None => {
            canonical_mime = sniffed_mime.clone();
            canonical_ext = ext_for_mime(&sniffed_mime);
            path = compute_path(owner_id, canonical_ext);
            storage::storage().put(&path, &bytes)?;
            initial_size = bytes.len() as i64;
        }
    }

    let mut conn = ctx.conn().await?;
    let insertable = FileInsertable {
        owner_id,
        path: path.clone(),
        mime: canonical_mime.clone(),
        size: initial_size,
    };
    let file = files_gen::create(&mut conn, &insertable).await?;
    drop(conn);

    cata_log!(
        Info,
        format!(
            "uploaded file id={} owner_id={} sniffed={} canonical_mime={} canonical_path={} sync_size={}",
            file.id, file.owner_id, sniffed_mime, file.mime, file.path, initial_size
        )
    );

    match processor {
        Some(p) => spawn_processing(file.clone(), bytes, p, path, ctx.pool().clone()),
        None => {}
    }

    Ok(file)
}

fn sniff_mime(bytes: &[u8]) -> String {
    match infer::get(bytes) {
        Some(t) => t.mime_type().to_string(),
        None => "application/octet-stream".to_string(),
    }
}

fn compute_path(owner_id: i64, ext: &str) -> String {
    let now = chrono::Utc::now();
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

fn spawn_processing(file: File, bytes: Vec<u8>, processor: Arc<dyn FileProcessor>, canonical_path: String, pool: CtxPool) {
    tokio::spawn(async move {
        run_processor(file, bytes, processor, canonical_path, pool).await;
    });
}

async fn run_processor(file: File, bytes: Vec<u8>, processor: Arc<dyn FileProcessor>, canonical_path: String, pool: CtxPool) {
    let pctx = ProcessCtx {
        storage: storage::storage(),
        bytes,
        file: &file,
        canonical_path: &canonical_path,
    };
    let output = match processor.process(&pctx).await {
        Ok(o) => o,
        Err(e) => {
            cata_log!(Error, format!("file_processor failed for file_id={}: {}", file.id, e));
            return;
        }
    };

    let json = match serde_json::to_string(&output.variants) {
        Ok(s) => s,
        Err(e) => {
            cata_log!(Error, format!("variants JSON serialize failed for file_id={}: {}", file.id, e));
            return;
        }
    };

    let mut conn = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            cata_log!(Error, format!("finalize_processing: DB conn for file_id={}: {}", file.id, e));
            return;
        }
    };
    match files_model::finalize_processing(&mut conn, file.id, output.canonical_size, json).await {
        Ok(updated) => cata_log!(
            Info,
            format!(
                "processing finalized for file_id={} size={} variants={}",
                updated.id,
                updated.size,
                output.variants.len()
            )
        ),
        Err(e) => cata_log!(Error, format!("finalize_processing failed for file_id={}: {}", file.id, e)),
    }
}
