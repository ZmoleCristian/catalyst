#[cfg(not(target_arch = "wasm32"))]
use diesel::{AsChangeset, Identifiable, Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};

#[cfg(not(target_arch = "wasm32"))]
use crate::database::schema::files;
use crate::structs::file_visibility::FileVisibility;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Queryable, Selectable, Identifiable)]
#[diesel(table_name = files)]
#[cfg(not(target_arch = "wasm32"))]
pub struct File {
    pub created_at: i64,
    pub deleted_at: Option<i64>,
    pub id: i64,
    pub mime: String,
    pub owner_id: i64,
    pub path: String,
    pub size: i64,
    pub updated_at: i64,
    pub variants: String,
    pub visibility: FileVisibility,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(Insertable))]
#[cfg_attr(not(target_arch = "wasm32"), diesel(table_name = files))]
pub struct FileInsertable {
    pub mime: String,
    pub owner_id: i64,
    pub path: String,
    pub size: i64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(AsChangeset))]
#[cfg_attr(not(target_arch = "wasm32"), diesel(table_name = files))]
pub struct FilePatch {
    pub variants: Option<String>,
    pub visibility: Option<FileVisibility>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePublic {
    pub created_at: i64,
    pub id: i64,
    pub mime: String,
    pub owner_id: i64,
    pub path: String,
    pub size: i64,
    pub variants: String,
    pub visibility: FileVisibility,
}

#[cfg(not(target_arch = "wasm32"))]
impl From<File> for FilePublic {
    fn from(row: File) -> Self {
        Self {
            created_at: row.created_at,
            id: row.id,
            mime: row.mime,
            owner_id: row.owner_id,
            path: row.path,
            size: row.size,
            variants: row.variants,
            visibility: row.visibility,
        }
    }
}

pub struct UploadInput {
    pub bytes: Vec<u8>,
}

pub struct ServeOutput {
    pub file: File,
    pub bytes: Vec<u8>,
}

pub struct ServeVariantOutput {
    pub file: File,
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
