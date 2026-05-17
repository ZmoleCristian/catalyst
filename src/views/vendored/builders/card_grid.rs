use std::future::Future;
use std::sync::Arc;

use leptos::prelude::*;
use stylance::import_crate_style;

use crate::meltdown::MeltDown;
use crate::structs::vendored::list_query::{ListQuery, Page, Pagination};
pub use crate::structs::vendored::views::builders::{
    CardGridBuilder, CardGridFetcher, CardGridRender,
};

import_crate_style!(style, "src/views/vendored/builders/card_grid.module.scss");

impl<T, F, S> CardGridBuilder<T, F, S>
where
    T: Send + Sync + Clone + 'static,
    F: Default + Clone + Send + Sync + PartialEq + 'static,
    S: Default + Clone + Send + Sync + PartialEq + 'static,
{
    pub fn new<Fut, Fn0>(fetcher: Fn0) -> Self
    where
        Fn0: Fn(ListQuery<F, S>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Page<T>, MeltDown>> + Send + 'static,
    {
        let arc_fetcher: CardGridFetcher<T, F, S> =
            Arc::new(move |q| Box::pin(fetcher(q)));
        let render: CardGridRender<T> = Arc::new(|_| ().into_any());
        Self {
            fetcher: arc_fetcher,
            filter: Signal::derive(F::default),
            sort: Signal::derive(S::default),
            page_size: 24,
            grid_class: String::new(),
            render,
        }
    }

    pub fn filter_signal(mut self, signal: Signal<F>) -> Self {
        self.filter = signal;
        self
    }

    pub fn sort_signal(mut self, signal: Signal<S>) -> Self {
        self.sort = signal;
        self
    }

    pub fn page_size(mut self, n: u32) -> Self {
        self.page_size = n;
        self
    }

    pub fn grid_class(mut self, c: impl Into<String>) -> Self {
        self.grid_class = c.into();
        self
    }

    pub fn render<R>(mut self, render: R) -> Self
    where
        R: Fn(&T) -> AnyView + Send + Sync + 'static,
    {
        self.render = Arc::new(render);
        self
    }

    pub fn build(self) -> AnyView {
        let CardGridBuilder {
            fetcher,
            filter,
            sort,
            page_size,
            grid_class,
            render,
        } = self;
        let page = RwSignal::new(1u32);

        let resource = LocalResource::new(move || {
            let f = filter.get();
            let s = sort.get();
            let p = page.get();
            let fetcher = fetcher.clone();
            async move {
                let query = ListQuery {
                    filter: f,
                    sort: s,
                    pagination: Pagination::Offset { page: p, size: page_size },
                };
                fetcher(query).await
            }
        });

        let grid_class = format!("{} {}", style::grid, grid_class);
        let render_arc = render.clone();

        view! {
            <div class=grid_class.clone()>
                <Suspense fallback=move || view! { <div class=style::skeleton>"Loading..."</div> }>
                    {move || {
                        let render_arc = render_arc.clone();
                        match resource.get() {
                            None => ().into_any(),
                            Some(result) => match result.take() {
                                Err(err) => view! { <div class=style::error>{err.to_string()}</div> }.into_any(),
                                Ok(page_result) => {
                                    if page_result.items.is_empty() {
                                        return view! { <div class=style::empty>"No items."</div> }.into_any();
                                    }
                                    let cards = page_result
                                        .items
                                        .iter()
                                        .map(|row| render_arc(row))
                                        .collect::<Vec<_>>();
                                    cards.into_any()
                                }
                            },
                        }
                    }}
                </Suspense>
            </div>
        }
        .into_any()
    }
}
