use leptos::prelude::*;

use crate::structs::vendored::leptos::AlertKind;

#[component]
pub fn Alert(
    kind: AlertKind,
    #[prop(default = false)] dismissible: bool,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let dismissed = RwSignal::new(false);
    let children_stored = StoredValue::new(children);

    let on_dismiss = move |_ev: leptos::ev::MouseEvent| {
        dismissed.set(true);
    };

    view! {
        <Show when=move || !dismissed.get() fallback=|| ()>
            <div class=format!("alert {class}") data-kind=kind.as_str() role="alert">
                <div class="alert-body">
                    {children_stored.with_value(|c| c())}
                </div>
                <Show when=move || dismissible fallback=|| ()>
                    <button
                        class="alert-dismiss"
                        on:click=on_dismiss
                        aria-label="Dismiss"
                    >"\u{00d7}"</button>
                </Show>
            </div>
        </Show>
    }
}
