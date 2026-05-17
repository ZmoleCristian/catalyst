use serde::{Deserialize, Serialize};

use crate::structs::vendored::derives::SortFields;
use crate::structs::vendored::list_query::SortDir;

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, Hash)]
pub struct Sort<T: SortFields> {
    pub field: T::Field,
    pub dir: SortDir,
}

impl<T: SortFields> Clone for Sort<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: SortFields> Copy for Sort<T> {}

impl<T: SortFields> Sort<T> {
    pub const fn new(field: T::Field, dir: SortDir) -> Self {
        Self { field, dir }
    }
}
