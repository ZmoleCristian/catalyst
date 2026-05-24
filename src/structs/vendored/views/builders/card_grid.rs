use std::{future::Future, pin::Pin, sync::Arc};

use leptos::prelude::{AnyView, Signal};

use crate::{
    meltdown::MeltDown,
    structs::vendored::list_query::{ListQuery, Page},
};

pub type CardGridFetcher<T, F, S> = Arc<dyn Fn(ListQuery<F, S>) -> Pin<Box<dyn Future<Output = Result<Page<T>, MeltDown>>>> + Send + Sync>;

pub type CardGridRender<T> = Arc<dyn Fn(&T) -> AnyView + Send + Sync>;

#[derive(Clone)]
pub enum CardGridCacheEntry<T> {
    Loading,
    Ok(Page<T>),
    Err(String),
}

pub struct CardGridBuilder<T, F, S>
where
    T: Send + Sync + Clone + 'static,
    F: Default + Clone + Send + Sync + Eq + std::hash::Hash + 'static,
    S: Default + Clone + Send + Sync + Eq + std::hash::Hash + 'static,
{
    pub fetcher: CardGridFetcher<T, F, S>,
    pub filter: Signal<F>,
    pub sort: Signal<S>,
    pub page_size: u32,
    pub grid_class: String,
    pub render: CardGridRender<T>,
    pub preload_forward: u32,
    pub preload_backward: u32,
}
