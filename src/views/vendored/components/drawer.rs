use leptos::prelude::*;

use crate::structs::vendored::leptos::DrawerSide;
use crate::views::vendored::signals::url::use_query_dialog;

#[component]
pub fn Drawer(
    name: &'static str,
    side: DrawerSide,
    title: String,
    children: ChildrenFn,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let dialog = use_query_dialog(name);
    let visible = dialog.visible;
    let children_stored = StoredValue::new(children);
    let title_stored = StoredValue::new(title);

    let on_overlay = move |_ev: leptos::ev::MouseEvent| {
        dialog.close();
    };
    let on_close = move |_ev: leptos::ev::MouseEvent| {
        dialog.close();
    };

    view! {
        <Show when=move || visible.get() fallback=|| ()>
            <div class="drawer-overlay" on:click=on_overlay></div>
            <aside
                class=format!("drawer {class}")
                data-side=side.as_str()
                role="dialog"
                aria-modal="true"
            >
                <header class="drawer-header">
                    <h2 class="drawer-title">{title_stored.get_value()}</h2>
                    <button class="drawer-close" on:click=on_close aria-label="Close">"\u{00d7}"</button>
                </header>
                <div class="drawer-body">
                    {children_stored.with_value(|c| c())}
                </div>
            </aside>
        </Show>
    }
}
