use serde::{Deserialize, Serialize};

use crate::structs::vendored::derives::{EnumIter, SortFields};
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

impl<T: SortFields> Default for Sort<T> {
    fn default() -> Self {
        Self {
            field: <T::Field as EnumIter>::ALL[0],
            dir: SortDir::Desc,
        }
    }
}
