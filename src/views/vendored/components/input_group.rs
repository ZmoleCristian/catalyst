use leptos::prelude::*;

#[component]
pub fn InputGroup(
    #[prop(into, default = String::new())] prefix: String,
    #[prop(into, default = String::new())] suffix: String,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let prefix_stored = StoredValue::new(prefix);
    let suffix_stored = StoredValue::new(suffix);
    let class_stored = StoredValue::new(class);
    let children_stored = StoredValue::new(children);

    let prefix_view = move || {
        let text = prefix_stored.get_value();
        if text.is_empty() {
            None
        } else {
            Some(view! { <span class="input-group-affix" data-position="prefix">{text}</span> })
        }
    };
    let suffix_view = move || {
        let text = suffix_stored.get_value();
        if text.is_empty() {
            None
        } else {
            Some(view! { <span class="input-group-affix" data-position="suffix">{text}</span> })
        }
    };

    view! {
        <div class=format!("input-group {}", class_stored.get_value())>
            {prefix_view}
            <div class="input-group-control">
                {children_stored.with_value(|c| c())}
            </div>
            {suffix_view}
        </div>
    }
}
