use std::path::PathBuf;

use tokio::fs;
use tokio::io::AsyncWriteExt;

use crate::meltdown::*;

const UPLOADS_ROOT: &str = "storage/uploads";

pub fn allowed_ext(content_type: &str) -> Result<&'static str, MeltDown> {
    match content_type {
        "image/jpeg" | "image/jpg" => Ok("jpg"),
        "image/png" => Ok("png"),
        "image/webp" => Ok("webp"),
        "image/gif" => Ok("gif"),
        "application/pdf" => Ok("pdf"),
        other => Err(MeltDown::new(
            MeltType::ValidationFailed,
            format!("unsupported file type: {other}"),
        )),
    }
}

pub async fn save_to_uploads(
    category_dir: &str,
    filename_stem: &str,
    bytes: &[u8],
    ext: &str,
) -> Result<String, MeltDown> {
    let category_path = PathBuf::from(UPLOADS_ROOT).join(category_dir);
    fs::create_dir_all(&category_path).await.map_err(|e| {
        MeltDown::new(
            MeltType::FileOperationFailed,
            format!("uploads dir create failed: {e}"),
        )
    })?;
    let ts = chrono::Utc::now().timestamp_millis();
    let filename = format!("{filename_stem}_{ts}.{ext}");
    let path = category_path.join(&filename);
    let mut file = fs::File::create(&path).await.map_err(|e| {
        MeltDown::new(
            MeltType::FileOperationFailed,
            format!("uploads file create failed: {e}"),
        )
    })?;
    file.write_all(bytes).await.map_err(|e| {
        MeltDown::new(
            MeltType::FileOperationFailed,
            format!("uploads file write failed: {e}"),
        )
    })?;
    file.flush().await.map_err(|e| {
        MeltDown::new(
            MeltType::FileOperationFailed,
            format!("uploads file flush failed: {e}"),
        )
    })?;
    Ok(format!("/uploads/{category_dir}/{filename}"))
}
