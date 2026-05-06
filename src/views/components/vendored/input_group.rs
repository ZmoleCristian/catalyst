use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/components/vendored/input_group.module.scss");

#[component]
pub fn InputGroup(
    #[prop(into, default = String::new())] prefix: String,
    #[prop(into, default = String::new())] suffix: String,
    children: ChildrenFn,
) -> impl IntoView {
    let prefix_stored = StoredValue::new(prefix);
    let suffix_stored = StoredValue::new(suffix);
    let children_stored = StoredValue::new(children);

    let prefix_view = move || {
        let text = prefix_stored.get_value();
        if text.is_empty() {
            None
        } else {
            Some(view! { <span class=style::affix data-position="prefix">{text}</span> })
        }
    };
    let suffix_view = move || {
        let text = suffix_stored.get_value();
        if text.is_empty() {
            None
        } else {
            Some(view! { <span class=style::affix data-position="suffix">{text}</span> })
        }
    };

    view! {
        <div class=style::group>
            {prefix_view}
            <div class=style::control>
                {children_stored.with_value(|c| c())}
            </div>
            {suffix_view}
        </div>
    }
}
