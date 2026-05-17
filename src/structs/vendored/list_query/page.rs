use serde::{Deserialize, Serialize};

use crate::structs::vendored::list_query::Pagination;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub pagination: Pagination,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<i64>,
}

impl<T> Page<T> {
    pub fn offset(items: Vec<T>, total: i64, page: u32, size: u32) -> Self {
        Self {
            items,
            pagination: Pagination::Offset { page, size },
            total: Some(total),
            next_cursor: None,
        }
    }
    pub fn map<U, F: FnMut(T) -> U>(self, f: F) -> Page<U> {
        Page {
            items: self.items.into_iter().map(f).collect(),
            pagination: self.pagination,
            total: self.total,
            next_cursor: self.next_cursor,
        }
    }
}
