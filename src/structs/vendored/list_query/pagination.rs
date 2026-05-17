use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Pagination {
    Offset { page: u32, size: u32 },
    Cursor { after: Option<i64>, size: u32 },
}

impl Pagination {
    pub const fn offset(page: u32, size: u32) -> Self {
        Self::Offset { page, size }
    }
    pub const fn size(self) -> u32 {
        match self {
            Self::Offset { size, .. } => size,
            Self::Cursor { size, .. } => size,
        }
    }
}
