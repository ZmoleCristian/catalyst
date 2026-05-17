use leptos::prelude::*;

#[component]
pub fn YearSelect(
    value: RwSignal<String>,
    #[prop(into)] id: String,
    #[prop(default = 1990)] min_year: i32,
    #[prop(default = 2026)] max_year: i32,
    #[prop(into, default = String::from("— year —"))] placeholder: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let years: Vec<i32> = (min_year..=max_year).rev().collect();

    let toggle = move |_| open.update(|o| *o = !*o);
    let on_blur = move |_| open.set(false);

    view! {
        <div class=format!("year-select {class}")>
            <button
                type="button"
                id=id
                class="year-select-trigger"
                on:click=toggle
                on:blur=on_blur
            >
                {move || match value.with(|s| s.is_empty()) {
                    true => view! { <span class="year-select-placeholder">{placeholder.clone()}</span> }.into_any(),
                    false => view! { <span>{value.get()}</span> }.into_any(),
                }}
                <span class="year-select-caret">"▾"</span>
            </button>

            <Show when=move || open.get() fallback=|| ()>
                <div class="year-select-panel">
                    <div class="year-select-grid">
                        {years.clone().into_iter().map(|y| {
                            let s = y.to_string();
                            let s_value = s.clone();
                            let s_for_sel = s.clone();
                            let s_for_view = s.clone();
                            let on_pick = move |_| {
                                value.set(s_value.clone());
                                open.set(false);
                            };
                            let cell_class = move || match value.with(|v| v == &s_for_sel) {
                                true => "year-select-cell year-select-cell-active".to_string(),
                                false => "year-select-cell".to_string(),
                            };
                            view! {
                                <button type="button" class=cell_class on:mousedown=on_pick>{s_for_view}</button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </Show>
        </div>
    }
}
