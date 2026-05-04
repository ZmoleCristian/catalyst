use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use crate::database::schema::postari;
#[cfg(not(target_arch = "wasm32"))]
use diesel::{AsChangeset, Identifiable, Insertable, Queryable, Selectable};

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Queryable, Selectable, Identifiable)]
#[diesel(table_name = postari)]
#[cfg(not(target_arch = "wasm32"))]
pub struct Postari {
    pub created_at: i64,
    pub id: i64,
    pub title: String,
    pub updated_at: i64,
    pub user_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(Insertable))]
#[cfg_attr(not(target_arch = "wasm32"), diesel(table_name = postari))]
pub struct PostariInsertable {
    pub title: String,
    pub user_id: i64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(AsChangeset))]
#[cfg_attr(not(target_arch = "wasm32"), diesel(table_name = postari))]
pub struct PostariPatch {
    pub title: Option<String>,
    pub user_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostariPublic {
    pub created_at: i64,
    pub id: i64,
    pub title: String,
    pub updated_at: i64,
    pub user_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostariAdmin {
    pub created_at: i64,
    pub id: i64,
    pub title: String,
    pub updated_at: i64,
    pub user_id: i64,
}

#[cfg(not(target_arch = "wasm32"))]
impl From<Postari> for PostariPublic {
    fn from(row: Postari) -> Self {
        Self {
            created_at: row.created_at,
            id: row.id,
            title: row.title,
            updated_at: row.updated_at,
            user_id: row.user_id,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl From<Postari> for PostariAdmin {
    fn from(row: Postari) -> Self {
        Self {
            created_at: row.created_at,
            id: row.id,
            title: row.title,
            updated_at: row.updated_at,
            user_id: row.user_id,
        }
    }
}

#[derive(Debug, Clone, ::serde::Serialize)]
pub struct PostariTableRow {
    pub created_at: i64,
    pub id: i64,
    pub title: String,
    pub updated_at: i64,
    pub user_id: i64,
}

impl From<PostariPublic> for PostariTableRow {
    fn from(row: PostariPublic) -> Self {
        Self {
            created_at: row.created_at,
            id: row.id,
            title: row.title,
            updated_at: row.updated_at,
            user_id: row.user_id,
        }
    }
}

