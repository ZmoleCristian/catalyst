use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use crate::database::schema::files;
#[cfg(not(target_arch = "wasm32"))]
use diesel::{AsChangeset, Identifiable, Insertable, Queryable, Selectable};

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
    pub visibility: crate::structs::generated::enums::FileVisibility,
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
    pub visibility: Option<crate::structs::generated::enums::FileVisibility>,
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
    pub visibility: crate::structs::generated::enums::FileVisibility,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAdmin {
    pub created_at: i64,
    pub deleted_at: Option<i64>,
    pub id: i64,
    pub mime: String,
    pub owner_id: i64,
    pub path: String,
    pub size: i64,
    pub updated_at: i64,
    pub variants: String,
    pub visibility: crate::structs::generated::enums::FileVisibility,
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

#[cfg(not(target_arch = "wasm32"))]
impl From<File> for FileAdmin {
    fn from(row: File) -> Self {
        Self {
            created_at: row.created_at,
            deleted_at: row.deleted_at,
            id: row.id,
            mime: row.mime,
            owner_id: row.owner_id,
            path: row.path,
            size: row.size,
            updated_at: row.updated_at,
            variants: row.variants,
            visibility: row.visibility,
        }
    }
}

