use std::{collections::HashMap, future::Future, sync::Arc};

use leptos::prelude::*;
use leptos::web_sys;

pub use crate::structs::vendored::views::builders::{CellAlign, Col, ColRender, ColumnFilter, ColumnFilterTrigger, RowClassFn, RowKeyFn, TableBuilder, TableFetcher};
use crate::{
    meltdown::MeltDown,
    structs::vendored::{
        derives::{EnumIter, SortFields},
        enum_options::EnumOptions,
        list_query::{ListQuery, Page, Pagination, Sort, SortDir},
    },
};

impl<T> Col<T>
where
    T: SortFields,
{
    pub fn new<R, V>(label: impl Into<String>, render: R) -> Self
    where
        R: Fn(&T) -> V + Send + Sync + 'static,
        V: IntoView + 'static,
    {
        Self {
            label: label.into(),
            render: Arc::new(move |row| render(row).into_any()),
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
    <T as SortFields>::Field: PartialEq,
{
    pub fn new<Fut, Fn0>(fetcher: Fn0) -> Self
    where
        Fn0: Fn(ListQuery<F, Sort<T>>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Page<T>, MeltDown>> + 'static,
    {
        let arc_fetcher: TableFetcher<T, F> = Arc::new(move |q| Box::pin(fetcher(q)));
        let default_sort = Sort::new(<<T as SortFields>::Field as EnumIter>::ALL[0], SortDir::Desc);
        let row_class: RowClassFn<T> = Arc::new(|_| String::new());
        let key: RowKeyFn<T> = Arc::new(|_| 0i64);
        Self {
            fetcher: arc_fetcher,
            filter: RwSignal::new(F::default()),
            sort: Signal::derive(move || default_sort),
            page_size: 25,
            columns: Vec::new(),
            row_class,
            key,
            filters: Vec::new(),
        }
    }

    pub fn filter_signal(mut self, signal: RwSignal<F>) -> Self {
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

    pub fn key<K>(mut self, key: K) -> Self
    where
        K: Fn(&T) -> i64 + Send + Sync + 'static,
    {
        self.key = Arc::new(key);
        self
    }

    pub fn filter_column_enum<E, GetF, SetF>(mut self, column_label: impl Into<String>, get: GetF, set: SetF) -> Self
    where
        E: EnumOptions + Send + Sync + 'static,
        GetF: Fn(&F) -> Vec<E> + Send + Sync + 'static,
        SetF: Fn(&mut F, Vec<E>) + Send + Sync + 'static,
    {
        let get = Arc::new(get);
        let set = Arc::new(set);
        let trigger: ColumnFilterTrigger<F> = Arc::new(move |filter_sig: RwSignal<F>, open: RwSignal<bool>| {
            let get = get.clone();
            let set = set.clone();
            render_enum_filter::<E, F>(filter_sig, open, get, set)
        });
        self.filters.push(ColumnFilter { column_label: column_label.into(), trigger });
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
            key,
            filters,
        } = self;

        let columns = Arc::new(columns);
        let page = RwSignal::new(1u32);
        let items: RwSignal<Option<Vec<T>>> = RwSignal::new(None);
        let error: RwSignal<Option<String>> = RwSignal::new(None);
        let total_pages: RwSignal<u32> = RwSignal::new(1);

        let mut filter_map: HashMap<String, (ColumnFilterTrigger<F>, RwSignal<bool>)> = HashMap::new();
        for cf in filters {
            filter_map.insert(cf.column_label, (cf.trigger, RwSignal::new(false)));
        }
        let filter_map = Arc::new(filter_map);

        let sort_rw: RwSignal<Sort<T>> = RwSignal::new(sort.get_untracked());
        Effect::new(move |_| {
            sort_rw.set(sort.get());
        });
        Effect::new(move |prev: Option<(F, Sort<T>)>| {
            let f = filter.get();
            let s = sort_rw.get();
            let changed = match prev.as_ref() {
                None => false,
                Some((pf, ps)) => pf != &f || ps != &s,
            };
            match changed {
                true => page.set(1),
                false => {}
            }
            (f, s)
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

        Effect::new(move |_| {
            match resource.get() {
                None => {}
                Some(result) => match result.take() {
                    Err(err) => {
                        error.set(Some(err.to_string()));
                    }
                    Ok(pg) => {
                        let len = pg.items.len();
                        let total = match pg.total {
                            Some(t) => t,
                            None => len as i64,
                        };
                        let pages = match page_size {
                            0 => 1,
                            sz => ((total.max(0) as u32 + sz - 1) / sz).max(1),
                        };
                        total_pages.set(pages);
                        items.set(Some(pg.items));
                        error.set(None);
                    }
                },
            }
        });

        let header_cols = columns.clone();
        let body_cols = columns.clone();
        let body_row_class = row_class.clone();
        let key_for_for = key.clone();
        let header_filter_map = filter_map.clone();

        view! {
            <div class="datatable-wrap">
                <table class="datatable">
                    <thead class="datatable-thead">
                        <tr>
                            {move || {
                                let s = sort_rw.get();
                                header_cols
                                    .iter()
                                    .map(|col| {
                                        let filter_slot = header_filter_map
                                            .get(&col.label)
                                            .map(|(trigger, open)| (trigger.clone(), *open));
                                        header_cell(col, s, sort_rw, filter_slot, filter)
                                    })
                                    .collect::<Vec<_>>()
                            }}
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            match error.get() {
                                Some(msg) => view! {
                                    <tr><td colspan="99" class="datatable-error">{msg}</td></tr>
                                }.into_any(),
                                None => match items.get() {
                                    None => view! {
                                        <tr><td colspan="99" class="datatable-skeleton">"Loading..."</td></tr>
                                    }.into_any(),
                                    Some(v) => match v.is_empty() {
                                        true => view! {
                                            <tr><td colspan="99" class="datatable-empty">"No items."</td></tr>
                                        }.into_any(),
                                        false => ().into_any(),
                                    }
                                }
                            }
                        }}
                        <For
                            each=move || items.with(|opt| match opt {
                                Some(v) => v.clone(),
                                None => Vec::new(),
                            })
                            key=move |item| key_for_for(item)
                            children=move |item: T| {
                                body_row(&item, &body_cols, &body_row_class)
                            }
                        />
                    </tbody>
                </table>
                {move || {
                    let pages = total_pages.get();
                    render_nav(pages, page)
                }}
            </div>
        }
        .into_any()
    }
}

fn render_nav(total_pages: u32, page: RwSignal<u32>) -> AnyView {
    match total_pages > 1 {
        false => ().into_any(),
        true => {
            let cur = page.get();
            view! {
                <nav class="datatable-pagination" aria-label="Pagination">
                    <button
                        class="datatable-page-btn"
                        type="button"
                        disabled={move || page.get() <= 1}
                        on:click={move |_ev| page.update(|p| *p = p.saturating_sub(1).max(1))}
                    >
                        "Prev"
                    </button>
                    <span class="datatable-page-indicator">
                        {format!("Page {cur} / {total_pages}")}
                    </span>
                    <button
                        class="datatable-page-btn"
                        type="button"
                        disabled={move || page.get() >= total_pages}
                        on:click={move |_ev| page.update(|p| *p = (*p + 1).min(total_pages))}
                    >
                        "Next"
                    </button>
                </nav>
            }.into_any()
        }
    }
}

fn header_cell<T, F>(
    col: &Col<T>,
    current: Sort<T>,
    sort_rw: RwSignal<Sort<T>>,
    filter_slot: Option<(ColumnFilterTrigger<F>, RwSignal<bool>)>,
    filter_sig: RwSignal<F>,
) -> AnyView
where
    T: SortFields + Send + Sync + 'static,
    F: Clone + Send + Sync + 'static,
{
    let label = col.label.clone();
    let align = align_class(col.align);
    let header_class = format!("datatable-th {}", align);

    let (filter_view, header_toggle): (AnyView, Option<RwSignal<bool>>) = match filter_slot {
        None => (().into_any(), None),
        Some((trigger, open)) => (trigger(filter_sig, open), Some(open)),
    };

    match col.sort_field {
        None => match header_toggle {
            None => view! {
                <th class=header_class>
                    <span class="datatable-th-label">{label}</span>
                    {filter_view}
                </th>
            }
            .into_any(),
            Some(open) => {
                let cls = format!("{} datatable-th-filterable", header_class);
                view! {
                    <th
                        class=cls
                        on:click=move |_| open.update(|v| *v = !*v)
                    >
                        <span class="datatable-th-label">{label}</span>
                        {filter_view}
                    </th>
                }
                .into_any()
            }
        },
        Some(field) => {
            let sort_state = match current.field == field {
                true => match current.dir {
                    SortDir::Asc => "asc",
                    SortDir::Desc => "desc",
                },
                false => "none",
            };
            let cls = format!("{} datatable-th-sortable", header_class);
            view! {
                <th
                    class=cls
                    data-sort=sort_state
                    on:click=move |_| {
                        let current = sort_rw.get_untracked();
                        let next = match current.field == field {
                            true => Sort::new(field, current.dir.flip()),
                            false => Sort::new(field, SortDir::Asc),
                        };
                        sort_rw.set(next);
                    }
                >
                    <span class="datatable-th-label">{label}</span>
                    {filter_view}
                </th>
            }
            .into_any()
        }
    }
}

fn render_enum_filter<E, F>(
    filter_sig: RwSignal<F>,
    open: RwSignal<bool>,
    get: Arc<dyn Fn(&F) -> Vec<E> + Send + Sync>,
    set: Arc<dyn Fn(&mut F, Vec<E>) + Send + Sync>,
) -> AnyView
where
    E: EnumOptions + Send + Sync + 'static,
    F: Clone + Send + Sync + 'static,
{
    let toggle_open = move |ev: web_sys::MouseEvent| {
        ev.stop_propagation();
        open.update(|v| *v = !*v);
    };
    let close = move |_ev: web_sys::MouseEvent| {
        open.set(false);
    };
    let stop = move |ev: web_sys::MouseEvent| {
        ev.stop_propagation();
    };

    let get_for_attr = get.clone();
    let active_attr = move || {
        let n = filter_sig.with(|f| get_for_attr(f).len());
        match n > 0 {
            true => "true",
            false => "false",
        }
    };

    let get_for_badge = get.clone();
    let badge = move || {
        let n = filter_sig.with(|f| get_for_badge(f).len());
        match n {
            0 => view! { <span></span> }.into_any(),
            x => view! { <span class="datatable-filter-badge">{x.to_string()}</span> }.into_any(),
        }
    };

    view! {
        <span class="datatable-filter-host" on:click=stop>
            <button
                type="button"
                class="datatable-filter-trigger"
                data-active=active_attr
                on:click=toggle_open
                aria-label="Filter column"
            >
                <span class="datatable-filter-glyph">"\u{25BE}"</span>
                {badge}
            </button>
            {move || match open.get() {
                false => ().into_any(),
                true => render_enum_panel::<E, F>(filter_sig, get.clone(), set.clone(), close).into_any(),
            }}
        </span>
    }
    .into_any()
}

fn render_enum_panel<E, F>(
    filter_sig: RwSignal<F>,
    get: Arc<dyn Fn(&F) -> Vec<E> + Send + Sync>,
    set: Arc<dyn Fn(&mut F, Vec<E>) + Send + Sync>,
    close: impl Fn(web_sys::MouseEvent) + Send + Sync + Clone + 'static,
) -> impl IntoView
where
    E: EnumOptions + Send + Sync + 'static,
    F: Clone + Send + Sync + 'static,
{
    let options = <E as EnumOptions>::options();
    let all_values: Vec<E> = options.iter().map(|(v, _, _)| *v).collect();
    let total = all_values.len();

    let get_for_all_checked = get.clone();
    let get_for_toggle_all = get.clone();
    let set_all = set.clone();
    let all_values_for_toggle = all_values.clone();
    let all_checked = move || filter_sig.with(|f| get_for_all_checked(f).len() == total && total > 0);
    let on_toggle_all = move |_ev: web_sys::Event| {
        filter_sig.update(|f| {
            let current_len = get_for_toggle_all(f).len();
            match current_len == total {
                true => set_all(f, Vec::new()),
                false => set_all(f, all_values_for_toggle.clone()),
            }
        });
    };
    let all_row: AnyView = view! {
        <label class="datatable-filter-option datatable-filter-option-all">
            <input
                type="checkbox"
                prop:checked=all_checked
                on:change=on_toggle_all
            />
            <span>"All"</span>
        </label>
    }
    .into_any();

    let mut rows: Vec<AnyView> = Vec::with_capacity(total + 1);
    rows.push(all_row);
    for (value, label, _desc) in options.iter() {
        let value = *value;
        let label_owned = (*label).to_string();
        let get_checked = get.clone();
        let get_toggle = get.clone();
        let set_toggle = set.clone();
        let checked = move || filter_sig.with(|f| get_checked(f).contains(&value));
        let on_toggle = move |_ev: web_sys::Event| {
            filter_sig.update(|f| {
                let mut current = get_toggle(f);
                match current.iter().position(|x| *x == value) {
                    Some(idx) => {
                        current.remove(idx);
                    }
                    None => current.push(value),
                }
                set_toggle(f, current);
            });
        };
        rows.push(view! {
            <label class="datatable-filter-option">
                <input
                    type="checkbox"
                    prop:checked=checked
                    on:change=on_toggle
                />
                <span>{label_owned}</span>
            </label>
        }
        .into_any());
    }

    let get_clear = get.clone();
    let set_clear = set.clone();
    let on_clear = move |_ev: web_sys::MouseEvent| {
        filter_sig.update(|f| {
            let current = get_clear(f);
            match current.is_empty() {
                true => {}
                false => set_clear(f, Vec::new()),
            }
        });
    };

    view! {
        <div class="datatable-filter-backdrop" on:click=close.clone()></div>
        <div class="datatable-filter-panel">
            <div class="datatable-filter-options">{rows}</div>
            <div class="datatable-filter-panel-foot">
                <button type="button" class="datatable-filter-clear" on:click=on_clear>"Clear"</button>
            </div>
        </div>
    }
}

fn body_row<T: SortFields>(row: &T, columns: &[Col<T>], row_class: &RowClassFn<T>) -> AnyView {
    let cls = (row_class)(row);
    let tr_class = format!("datatable-tr {}", cls);
    let cells = columns
        .iter()
        .map(|col| {
            let align = align_class(col.align);
            let td_class = format!("datatable-td {}", align);
            let rendered = (col.render)(row);
            view! { <td class=td_class>{rendered}</td> }.into_any()
        })
        .collect::<Vec<_>>();
    view! { <tr class=tr_class>{cells}</tr> }.into_any()
}

fn align_class(a: CellAlign) -> &'static str {
    match a {
        CellAlign::Start => "datatable-align-start",
        CellAlign::Center => "datatable-align-center",
        CellAlign::End => "datatable-align-end",
    }
}
