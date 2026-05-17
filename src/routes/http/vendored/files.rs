use axum::{
    body::Body,
    extract::{rejection::JsonRejection, Extension, Json, Multipart, Path},
    http::{header, HeaderValue, StatusCode},
    response::Response,
    routing::{get, post},
    Router,
};

use crate::{
    cata_log,
    meltdown::*,
    routines,
    structs::{
        vendored::enums::FileVisibility,
        vendored::file_rows::{File, FilePublic},
        vendored::files::{FileUpdateBody, ServeOutput, ServeVariantOutput, SetVisibilityInput, UploadInput},
    },
    Ctx,
};

async fn upload_handler(Extension(ctx): Extension<Ctx>, mut multipart: Multipart) -> Result<Json<FilePublic>, MeltDown> {
    let mut filename = String::new();
    let mut bytes: Vec<u8> = Vec::new();
    let mut got_file = false;

    loop {
        let next = multipart.next_field().await;
        let field = match next {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(e) => return Err(MeltDown::new(MeltType::BadRequest, format!("multipart: {}", e))),
        };
        let name = match field.name() {
            Some(n) => n.to_string(),
            None => {
                cata_log!(Trace, "multipart: skipping unnamed field");
                continue;
            }
        };
        match name.as_str() {
            "file" => {
                match field.file_name() {
                    Some(n) => filename = n.to_string(),
                    None => {}
                }
                let raw = field.bytes().await.map_err(|e| MeltDown::new(MeltType::BadRequest, format!("multipart bytes: {}", e)))?;
                bytes = raw.to_vec();
                got_file = true;
            }
            other_name => {
                cata_log!(Trace, format!("multipart: skipping field {}", other_name));
                continue;
            }
        }
    }

    match got_file {
        true => {}
        false => return Err(MeltDown::validation_failed("multipart: missing field 'file'")),
    }

    cata_log!(Info, format!("file upload: filename={} size={}", filename, bytes.len()));
    let file: File = routines::vendored::files::upload::run(&ctx, UploadInput { filename, bytes }).await?;
    Ok(Json(FilePublic::from(file)))
}

async fn serve_handler(Extension(ctx): Extension<Ctx>, Path(file_id): Path<i64>) -> Result<Response, MeltDown> {
    let ServeOutput { file, bytes } = routines::vendored::files::serve::run(&ctx, file_id).await?;
    build_blob_response(&file.mime, &file.visibility, bytes)
}

async fn serve_variant_handler(Extension(ctx): Extension<Ctx>, Path((file_id, variant)): Path<(i64, String)>) -> Result<Response, MeltDown> {
    let ServeVariantOutput { file, bytes, .. } = routines::vendored::files::serve_variant::run(&ctx, file_id, variant).await?;
    let variant_mime = mime_for_path(&file.mime);
    build_blob_response(&variant_mime, &file.visibility, bytes)
}

async fn update_handler(Extension(ctx): Extension<Ctx>, Path(file_id): Path<i64>, body: Result<Json<FileUpdateBody>, JsonRejection>) -> Result<Json<FilePublic>, MeltDown> {
    let Json(body) = body?;
    let updated = routines::vendored::files::set_visibility::run(&ctx, SetVisibilityInput { file_id, visibility: body.visibility }).await?;
    Ok(Json(FilePublic::from(updated)))
}

async fn delete_handler(Extension(ctx): Extension<Ctx>, Path(file_id): Path<i64>) -> Result<StatusCode, MeltDown> {
    routines::vendored::files::delete::run(&ctx, file_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn build_blob_response(mime: &str, visibility: &FileVisibility, bytes: Vec<u8>) -> Result<Response, MeltDown> {
    let mime_value = match HeaderValue::from_str(mime) {
        Ok(v) => v,
        Err(e) => return Err(MeltDown::new(MeltType::FileOperationFailed, format!("invalid mime header: {}", e))),
    };
    let cache_value = match visibility {
        FileVisibility::Public => HeaderValue::from_static("public, max-age=31536000, immutable"),
        FileVisibility::Private => HeaderValue::from_static("private, no-store"),
    };
    let mut resp = Response::new(Body::from(bytes));
    resp.headers_mut().insert(header::CONTENT_TYPE, mime_value);
    resp.headers_mut().insert(header::CACHE_CONTROL, cache_value);
    Ok(resp)
}

fn mime_for_path(default: &str) -> String {
    default.to_string()
}

pub fn router() -> Router<Ctx> {
    Router::new()
        .route("/files", post(upload_handler))
        .route("/files/:id", get(serve_handler).patch(update_handler).delete(delete_handler))
        .route("/files/:id/:variant", get(serve_variant_handler))
}
