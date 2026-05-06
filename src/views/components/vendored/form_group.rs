use leptos::prelude::*;
use stylance::import_crate_style;

import_crate_style!(style, "src/views/components/vendored/form_group.module.scss");

#[component]
pub fn FormGroup(
    label: String,
    #[prop(default = String::new())] for_id: String,
    #[prop(into, default = String::new())] error: String,
    children: ChildrenFn,
) -> impl IntoView {
    let label_stored = StoredValue::new(label);
    let for_id_stored = StoredValue::new(for_id);
    let error_stored = StoredValue::new(error);
    let children_stored = StoredValue::new(children);

    let error_view = move || {
        let msg = error_stored.get_value();
        if msg.is_empty() {
            None
        } else {
            Some(view! { <p class=style::error>{msg}</p> })
        }
    };

    view! {
        <div class=style::group>
            <label class=style::label for=for_id_stored.get_value()>
                {label_stored.get_value()}
            </label>
            <div class=style::control>
                {children_stored.with_value(|c| c())}
            </div>
            {error_view}
        </div>
    }
}
