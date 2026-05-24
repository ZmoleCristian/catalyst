use std::{collections::HashMap, future::Future, hash::Hash, sync::Arc};

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::meltdown::MeltDown;
use crate::structs::vendored::list_query::{ListQuery, Page, Pagination};
pub use crate::structs::vendored::views::builders::{CardGridBuilder, CardGridCacheEntry, CardGridFetcher, CardGridRender};

impl<T, F, S> CardGridBuilder<T, F, S>
where
    T: Send + Sync + Clone + 'static,
    F: Default + Clone + Send + Sync + Eq + Hash + 'static,
    S: Default + Clone + Send + Sync + Eq + Hash + 'static,
{
    pub fn new<Fut, Fn0>(fetcher: Fn0) -> Self
    where
        Fn0: Fn(ListQuery<F, S>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Page<T>, MeltDown>> + 'static,
    {
        let arc_fetcher: CardGridFetcher<T, F, S> = Arc::new(move |q| Box::pin(fetcher(q)));
        let render: CardGridRender<T> = Arc::new(|_x| ().into_any());
        Self {
            fetcher: arc_fetcher,
            filter: Signal::derive(F::default),
            sort: Signal::derive(S::default),
            page_size: 24,
            grid_class: String::new(),
            render,
            preload_forward: 0,
            preload_backward: 0,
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

    pub fn preload_pages(mut self, n: u32) -> Self {
        self.preload_forward = n;
        self.preload_backward = n / 2;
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
            preload_forward,
            preload_backward,
        } = self;

        let page = RwSignal::new(1u32);
        let cache: RwSignal<HashMap<(F, S, u32), CardGridCacheEntry<T>>> = RwSignal::new(HashMap::new());
        let generation = RwSignal::new(0u64);

        let grid_class = format!("card-grid-grid {}", grid_class);
        let render_arc = render;
        let fallback_class = grid_class.clone();
        let render_class = grid_class;

        let kick_simple: Arc<dyn Fn(u32, F, S, u64) + Send + Sync> = Arc::new({
            let fetcher = fetcher.clone();
            move |target: u32, f_in: F, s_in: S, gen_id: u64| {
                let key = (f_in.clone(), s_in.clone(), target);
                let already = cache.with_untracked(|c| c.contains_key(&key));
                match already {
                    true => {}
                    false => {
                        cache.update(|c| {
                            c.insert(key.clone(), CardGridCacheEntry::Loading);
                        });
                        let fetcher = fetcher.clone();
                        let key_async = key;
                        spawn_local(async move {
                            let result = fetcher(ListQuery {
                                filter: f_in,
                                sort: s_in,
                                pagination: Pagination::Offset { page: target, size: page_size },
                            })
                            .await;
                            match gen_id == generation.get_untracked() {
                                false => {}
                                true => {
                                    cache.update(|c| {
                                        let entry = match result {
                                            Ok(pg) => CardGridCacheEntry::Ok(pg),
                                            Err(e) => CardGridCacheEntry::Err(e.to_string()),
                                        };
                                        c.insert(key_async, entry);
                                    });
                                }
                            }
                        });
                    }
                }
            }
        });

        let fire_window: Arc<dyn Fn(u32, F, S, u64) + Send + Sync> = Arc::new({
            let kick = kick_simple.clone();
            move |target_p: u32, f_in: F, s_in: S, gen_id: u64| {
                for offset in 1..=preload_forward {
                    kick(target_p + offset, f_in.clone(), s_in.clone(), gen_id);
                }
                for offset in 1..=preload_backward {
                    let target = target_p.saturating_sub(offset);
                    match target == 0 {
                        true => {}
                        false => kick(target, f_in.clone(), s_in.clone(), gen_id),
                    }
                }
                let window_radius = preload_forward.max(preload_backward);
                let max_dist = (window_radius * 2).max(2);
                cache.update(|c| {
                    c.retain(|key, _val| {
                        let kp = key.2;
                        let dist = match kp > target_p {
                            true => kp - target_p,
                            false => target_p - kp,
                        };
                        dist <= max_dist
                    });
                });
            }
        });

        let fetcher_eff = fetcher.clone();
        let fire_for_effect = fire_window.clone();
        let fire_for_async = fire_window.clone();
        Effect::new(move |prev: Option<(F, S)>| {
            let f = filter.get();
            let s = sort.get();
            let p = page.get();

            let changed = match prev.as_ref() {
                None => false,
                Some((pf, ps)) => pf != &f || ps != &s,
            };

            let mut current_gen = generation.get_untracked();
            match changed {
                false => {}
                true => {
                    cache.update(|c| c.clear());
                    generation.update(|g| *g += 1);
                    current_gen = generation.get_untracked();
                    page.set(1);
                }
            }

            let p = match changed {
                true => 1u32,
                false => p,
            };

            let current_key = (f.clone(), s.clone(), p);
            let current_status = cache.with_untracked(|c| c.get(&current_key).cloned());

            match current_status {
                Some(CardGridCacheEntry::Ok(_)) => {
                    fire_for_effect(p, f.clone(), s.clone(), current_gen);
                }
                Some(CardGridCacheEntry::Loading) => {}
                Some(CardGridCacheEntry::Err(_)) => {}
                None => {
                    cache.update(|c| {
                        c.insert(current_key.clone(), CardGridCacheEntry::Loading);
                    });
                    let fetcher = fetcher_eff.clone();
                    let key_async = current_key;
                    let f_async = f.clone();
                    let s_async = s.clone();
                    let gen_id = current_gen;
                    let fire = fire_for_async.clone();
                    spawn_local(async move {
                        let result = fetcher(ListQuery {
                            filter: f_async.clone(),
                            sort: s_async.clone(),
                            pagination: Pagination::Offset { page: p, size: page_size },
                        })
                        .await;
                        match gen_id == generation.get_untracked() {
                            false => {}
                            true => {
                                let was_ok = result.is_ok();
                                cache.update(|c| {
                                    let entry = match result {
                                        Ok(pg) => CardGridCacheEntry::Ok(pg),
                                        Err(e) => CardGridCacheEntry::Err(e.to_string()),
                                    };
                                    c.insert(key_async, entry);
                                });
                                match was_ok {
                                    false => {}
                                    true => fire(p, f_async, s_async, gen_id),
                                }
                            }
                        }
                    });
                }
            }

            (f, s)
        });

        view! {
            <div class="card-grid-wrap">
                {move || {
                    let cur = page.get();
                    let f = filter.get();
                    let s = sort.get();
                    let key = (f, s, cur);
                    let render_arc = render_arc.clone();
                    let grid_class = render_class.clone();
                    let fallback_class = fallback_class.clone();
                    let entry_opt = cache.with(|c| c.get(&key).cloned());
                    match entry_opt {
                        None => view! {
                            <div class=fallback_class>
                                <div class="card-grid-skeleton">"Loading..."</div>
                            </div>
                        }.into_any(),
                        Some(CardGridCacheEntry::Loading) => view! {
                            <div class=fallback_class>
                                <div class="card-grid-skeleton">"Loading..."</div>
                            </div>
                        }.into_any(),
                        Some(CardGridCacheEntry::Err(msg)) => view! {
                            <div class=grid_class>
                                <div class="card-grid-error">{msg}</div>
                            </div>
                        }.into_any(),
                        Some(CardGridCacheEntry::Ok(page_result)) => render_page(page_result, page_size, page, render_arc, grid_class),
                    }
                }}
            </div>
        }
        .into_any()
    }
}

fn render_page<T: Clone + 'static>(
    page_result: Page<T>,
    page_size: u32,
    page: RwSignal<u32>,
    render_arc: CardGridRender<T>,
    grid_class: String,
) -> AnyView {
    let known_total = match page_result.total {
        Some(t) => t,
        None => page_result.items.len() as i64,
    };
    let total_pages_calc: u32 = match page_size {
        0 => 1,
        sz => ((known_total.max(0) as u32 + sz - 1) / sz).max(1),
    };

    let body = match page_result.items.is_empty() {
        true => view! { <div class="card-grid-empty">"No items."</div> }.into_any(),
        false => page_result.items.iter().map(|row| render_arc(row)).collect::<Vec<_>>().into_any(),
    };

    let nav = match total_pages_calc > 1 {
        false => ().into_any(),
        true => {
            let cur = page.get();
            view! {
                <nav class="card-grid-pagination" aria-label="Pagination">
                    <button
                        class="card-grid-page-btn"
                        type="button"
                        disabled={move || page.get() <= 1}
                        on:click={move |_ev| page.update(|p| *p = p.saturating_sub(1).max(1))}
                    >
                        "Prev"
                    </button>
                    <span class="card-grid-page-indicator">
                        {format!("Page {cur} / {total_pages_calc}")}
                    </span>
                    <button
                        class="card-grid-page-btn"
                        type="button"
                        disabled={move || page.get() >= total_pages_calc}
                        on:click={move |_ev| page.update(|p| *p = (*p + 1).min(total_pages_calc))}
                    >
                        "Next"
                    </button>
                </nav>
            }.into_any()
        }
    };

    view! {
        <div class=grid_class>{body}</div>
        {nav}
    }.into_any()
}
