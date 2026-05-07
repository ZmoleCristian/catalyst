use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use crate::database::schema::users;
#[cfg(not(target_arch = "wasm32"))]
use diesel::{AsChangeset, Identifiable, Insertable, Queryable, Selectable};

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Queryable, Selectable, Identifiable)]
#[diesel(table_name = users)]
#[cfg(not(target_arch = "wasm32"))]
pub struct User {
    pub created_at: i64,
    pub deleted_at: Option<i64>,
    pub email: String,
    pub first_name: String,
    pub id: i64,
    pub last_name: String,
    pub password_hash: String,
    pub phone: String,
    pub role: crate::structs::generated::enums::UserRole,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(Insertable))]
#[cfg_attr(not(target_arch = "wasm32"), diesel(table_name = users))]
pub struct UserInsertable {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub password_hash: String,
    pub phone: String,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(AsChangeset))]
#[cfg_attr(not(target_arch = "wasm32"), diesel(table_name = users))]
pub struct UserPatch {
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub role: Option<crate::structs::generated::enums::UserRole>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublic {
    pub created_at: i64,
    pub email: String,
    pub first_name: String,
    pub id: i64,
    pub last_name: String,
    pub phone: String,
    pub role: crate::structs::generated::enums::UserRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAdmin {
    pub created_at: i64,
    pub deleted_at: Option<i64>,
    pub email: String,
    pub first_name: String,
    pub id: i64,
    pub last_name: String,
    pub phone: String,
    pub role: crate::structs::generated::enums::UserRole,
    pub updated_at: i64,
}

#[cfg(not(target_arch = "wasm32"))]
impl From<User> for UserPublic {
    fn from(row: User) -> Self {
        Self {
            created_at: row.created_at,
            email: row.email,
            first_name: row.first_name,
            id: row.id,
            last_name: row.last_name,
            phone: row.phone,
            role: row.role,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl From<User> for UserAdmin {
    fn from(row: User) -> Self {
        Self {
            created_at: row.created_at,
            deleted_at: row.deleted_at,
            email: row.email,
            first_name: row.first_name,
            id: row.id,
            last_name: row.last_name,
            phone: row.phone,
            role: row.role,
            updated_at: row.updated_at,
        }
    }
}

