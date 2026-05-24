use std::sync::Arc;

use leptos::prelude::*;

pub fn empty_slot() -> ChildrenFn {
    Arc::new(|| ().into_any())
}
