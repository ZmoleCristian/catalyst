use std::{future::Future, pin::Pin, sync::Arc};

use leptos::prelude::{AnyView, RwSignal, Signal};

use crate::{
    meltdown::MeltDown,
    structs::vendored::{
        derives::SortFields,
        list_query::{ListQuery, Page, Sort},
    },
};

pub type TableFetcher<T, F> = Arc<dyn Fn(ListQuery<F, Sort<T>>) -> Pin<Box<dyn Future<Output = Result<Page<T>, MeltDown>>>> + Send + Sync>;

pub type ColRender<T> = Arc<dyn Fn(&T) -> AnyView + Send + Sync>;
pub type RowClassFn<T> = Arc<dyn Fn(&T) -> String + Send + Sync>;
pub type RowKeyFn<T> = Arc<dyn Fn(&T) -> i64 + Send + Sync>;

pub type ColumnFilterTrigger<F> = Arc<dyn Fn(RwSignal<F>, RwSignal<bool>) -> AnyView + Send + Sync>;

pub struct ColumnFilter<F> {
    pub column_label: String,
    pub trigger: ColumnFilterTrigger<F>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellAlign {
    Start,
    Center,
    End,
}

pub struct Col<T>
where
    T: SortFields,
{
    pub label: String,
    pub render: ColRender<T>,
    pub sort_field: Option<<T as SortFields>::Field>,
    pub align: CellAlign,
}

pub struct TableBuilder<T, F>
where
    T: SortFields + Send + Sync + Clone + 'static,
    F: Default + Clone + Send + Sync + 'static,
{
    pub fetcher: TableFetcher<T, F>,
    pub filter: RwSignal<F>,
    pub sort: Signal<Sort<T>>,
    pub page_size: u32,
    pub columns: Vec<Col<T>>,
    pub row_class: RowClassFn<T>,
    pub key: RowKeyFn<T>,
    pub filters: Vec<ColumnFilter<F>>,
}
