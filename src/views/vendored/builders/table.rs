use std::future::Future;
use std::sync::Arc;

use leptos::prelude::*;
use stylance::import_crate_style;

pub use crate::structs::vendored::views::builders::{
    CellAlign, Col, ColRender, RowClassFn, TableBuilder, TableFetcher,
};

use crate::meltdown::MeltDown;
use crate::structs::vendored::derives::{EnumIter, SortFields};
use crate::structs::vendored::list_query::{ListQuery, Page, Pagination, Sort, SortDir};

import_crate_style!(style, "src/views/vendored/builders/table.module.scss");

impl<T> Col<T>
where
    T: SortFields,
{
    pub fn new<R>(label: impl Into<String>, render: R) -> Self
    where
        R: Fn(&T) -> AnyView + Send + Sync + 'static,
    {
        Self {
            label: label.into(),
            render: Arc::new(render),
            sort_field: None,
            align: CellAlign::Start,
        }
    }

    pub fn sortable(mut self, field: <T as SortFields>::Field) -> Self {
        self.sort_field = Some(field);
        self
    }

    pub fn align(mut self, a: CellAlign) -> Self {
        self.align = a;
        self
    }
}

impl<T, F> TableBuilder<T, F>
where
    T: SortFields + Send + Sync + Clone + PartialEq + 'static,
    F: Default + Clone + Send + Sync + PartialEq + 'static,
{
    pub fn new<Fut, Fn0>(fetcher: Fn0) -> Self
    where
        Fn0: Fn(ListQuery<F, Sort<T>>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Page<T>, MeltDown>> + Send + 'static,
    {
        let arc_fetcher: TableFetcher<T, F> = Arc::new(move |q| Box::pin(fetcher(q)));
        let default_sort = Sort::new(
            <<T as SortFields>::Field as EnumIter>::ALL[0],
            SortDir::Desc,
        );
        let row_class: RowClassFn<T> = Arc::new(|_| String::new());
        Self {
            fetcher: arc_fetcher,
            filter: Signal::derive(F::default),
            sort: Signal::derive(move || default_sort),
            page_size: 25,
            columns: Vec::new(),
            row_class,
        }
    }

    pub fn filter_signal(mut self, signal: Signal<F>) -> Self {
        self.filter = signal;
        self
    }

    pub fn sort_signal(mut self, signal: Signal<Sort<T>>) -> Self {
        self.sort = signal;
        self
    }

    pub fn page_size(mut self, n: u32) -> Self {
        self.page_size = n;
        self
    }

    pub fn columns(mut self, cols: impl IntoIterator<Item = Col<T>>) -> Self {
        self.columns = cols.into_iter().collect();
        self
    }

    pub fn row_class<R>(mut self, classifier: R) -> Self
    where
        R: Fn(&T) -> String + Send + Sync + 'static,
    {
        self.row_class = Arc::new(classifier);
        self
    }

    pub fn build(self) -> AnyView {
        let TableBuilder {
            fetcher,
            filter,
            sort,
            page_size,
            columns,
            row_class,
        } = self;

        let columns = Arc::new(columns);
        let row_class = row_class.clone();
        let page = RwSignal::new(1u32);

        let sort_rw: RwSignal<Sort<T>> = RwSignal::new(sort.get_untracked());
        Effect::new(move |_| {
            sort_rw.set(sort.get());
        });

        let resource = LocalResource::new(move || {
            let f = filter.get();
            let s = sort_rw.get();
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

        let header_cols = columns.clone();
        let body_cols = columns.clone();
        let body_row_class = row_class.clone();

        view! {
            <table class=style::table>
                <thead class=style::thead>
                    <tr>
                        {move || {
                            let s = sort_rw.get();
                            header_cols
                                .iter()
                                .map(|col| header_cell(col, s, sort_rw))
                                .collect::<Vec<_>>()
                        }}
                    </tr>
                </thead>
                <tbody>
                    <Suspense fallback=move || view! {
                        <tr><td colspan="99" class=style::skeleton>"Loading..."</td></tr>
                    }>
                        {move || {
                            let cols_for_body = body_cols.clone();
                            let row_class_for_body = body_row_class.clone();
                            match resource.get() {
                                None => ().into_any(),
                                Some(result) => match result.take() {
                                    Err(err) => view! {
                                        <tr><td colspan="99" class=style::error>{err.to_string()}</td></tr>
                                    }.into_any(),
                                    Ok(page_result) => {
                                        if page_result.items.is_empty() {
                                            return view! {
                                                <tr><td colspan="99" class=style::empty>"No items."</td></tr>
                                            }.into_any();
                                        }
                                        page_result
                                            .items
                                            .into_iter()
                                            .map(|row| body_row(&row, &cols_for_body, &row_class_for_body))
                                            .collect::<Vec<_>>()
                                            .into_any()
                                    }
                                },
                            }
                        }}
                    </Suspense>
                </tbody>
            </table>
        }
        .into_any()
    }
}

fn header_cell<T: SortFields + Send + Sync + 'static>(
    col: &Col<T>,
    current: Sort<T>,
    sort_rw: RwSignal<Sort<T>>,
) -> AnyView {
    let label = col.label.clone();
    let align = align_class(col.align);
    let header_class = format!("{} {}", style::th, align);

    match col.sort_field {
        None => view! { <th class=header_class>{label}</th> }.into_any(),
        Some(field) => {
            let indicator = match current.field == field {
                true => match current.dir {
                    SortDir::Asc => " \u{25B2}",
                    SortDir::Desc => " \u{25BC}",
                },
                false => "",
            };
            let cls = format!("{} {}", header_class, style::th_sortable);
            view! {
                <th
                    class=cls
                    on:click=move |_| {
                        let current = sort_rw.get_untracked();
                        let next = if current.field == field {
                            Sort::new(field, current.dir.flip())
                        } else {
                            Sort::new(field, SortDir::Asc)
                        };
                        sort_rw.set(next);
                    }
                >
                    {label}{indicator}
                </th>
            }
            .into_any()
        }
    }
}

fn body_row<T: SortFields>(
    row: &T,
    columns: &[Col<T>],
    row_class: &RowClassFn<T>,
) -> AnyView {
    let cls = (row_class)(row);
    let tr_class = format!("{} {}", style::tr, cls);
    let cells = columns
        .iter()
        .map(|col| {
            let align = align_class(col.align);
            let td_class = format!("{} {}", style::td, align);
            let rendered = (col.render)(row);
            view! { <td class=td_class>{rendered}</td> }.into_any()
        })
        .collect::<Vec<_>>();
    view! { <tr class=tr_class>{cells}</tr> }.into_any()
}

fn align_class(a: CellAlign) -> &'static str {
    match a {
        CellAlign::Start => style::align_start,
        CellAlign::Center => style::align_center,
        CellAlign::End => style::align_end,
    }
}

