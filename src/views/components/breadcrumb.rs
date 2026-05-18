#![allow(non_snake_case)]

use leptos::prelude::*;
use leptos_router::components::A;

pub use crate::structs::vendored::leptos::BreadcrumbItem;
use crate::structs::vendored::leptos::RouteName;

#[component]
pub fn Breadcrumb(items: Vec<BreadcrumbItem>, #[prop(optional, into)] class: String) -> impl IntoView {
    let last_idx = items.len().saturating_sub(1);
    view! {
        <nav class=format!("breadcrumb {class}") aria-label="breadcrumb">
            <ol class="breadcrumb-list">
                {items.into_iter().enumerate().map(|(idx, item)| {
                    let is_last = idx == last_idx;
                    let show_chevron = idx > 0;
                    view! {
                        <li class="breadcrumb-item">
                            <Show when=move || show_chevron fallback=|| ()>
                                <span class="breadcrumb-sep" aria-hidden="true">"\u{203A}"</span>
                            </Show>
                            {render_crumb(item.clone(), is_last)}
                        </li>
                    }
                }).collect_view()}
            </ol>
        </nav>
    }
}

fn render_crumb(item: BreadcrumbItem, is_last: bool) -> AnyView {
    let label = item.label.clone();
    let route_opt = match is_last {
        true => Option::<RouteName>::None,
        false => item.to.clone(),
    };
    match route_opt {
        Some(route) => {
            let href = route.path().to_string();
            view! {
                <A href=href>
                    <span class="breadcrumb-link">{label}</span>
                </A>
            }
            .into_any()
        }
        None => view! {
            <span class="breadcrumb-current" aria-current="page">{label}</span>
        }
        .into_any(),
    }
}
