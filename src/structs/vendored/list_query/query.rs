use serde::{Deserialize, Serialize};

use crate::structs::vendored::list_query::Pagination;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ListQuery<F, S> {
    pub filter: F,
    pub sort: S,
    pub pagination: Pagination,
}

impl<F: Default, S: Default> Default for ListQuery<F, S> {
    fn default() -> Self {
        Self {
            filter: F::default(),
            sort: S::default(),
            pagination: Pagination::Offset { page: 1, size: 25 },
        }
    }
}
