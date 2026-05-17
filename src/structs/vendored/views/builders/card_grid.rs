use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use leptos::prelude::{AnyView, Signal};

use crate::meltdown::MeltDown;
use crate::structs::vendored::list_query::{ListQuery, Page};

pub type CardGridFetcher<T, F, S> = Arc<
    dyn Fn(ListQuery<F, S>) -> Pin<Box<dyn Future<Output = Result<Page<T>, MeltDown>> + Send>>
        + Send
        + Sync,
>;

pub type CardGridRender<T> = Arc<dyn Fn(&T) -> AnyView + Send + Sync>;

pub struct CardGridBuilder<T, F, S>
where
    T: Send + Sync + Clone + 'static,
    F: Default + Clone + Send + Sync + 'static,
    S: Default + Clone + Send + Sync + 'static,
{
    pub fetcher: CardGridFetcher<T, F, S>,
    pub filter: Signal<F>,
    pub sort: Signal<S>,
    pub page_size: u32,
    pub grid_class: String,
    pub render: CardGridRender<T>,
}
