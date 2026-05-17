use serde::{Deserialize, Serialize};

use crate::structs::vendored::{enums::FileVisibility, file_rows::File};

pub struct UploadInput {
    pub filename: String,
    pub bytes: Vec<u8>,
}

pub struct ServeOutput {
    pub file: File,
    pub bytes: Vec<u8>,
}

pub struct ServeVariantOutput {
    pub file: File,
    pub variant: String,
    pub path: String,
    pub bytes: Vec<u8>,
}

pub struct SetVisibilityInput {
    pub file_id: i64,
    pub visibility: FileVisibility,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FileUpdateBody {
    pub visibility: FileVisibility,
}
