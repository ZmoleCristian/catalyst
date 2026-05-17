use leptos::prelude::*;

#[component]
pub fn FormGroup(
    label: String,
    #[prop(default = String::new())] for_id: String,
    #[prop(into, default = String::new())] error: String,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let label_stored = StoredValue::new(label);
    let for_id_stored = StoredValue::new(for_id);
    let error_stored = StoredValue::new(error);
    let class_stored = StoredValue::new(class);
    let children_stored = StoredValue::new(children);

    let error_view = move || {
        let msg = error_stored.get_value();
        if msg.is_empty() {
            None
        } else {
            Some(view! { <p class="form-group-error">{msg}</p> })
        }
    };

    view! {
        <div class=format!("form-group {}", class_stored.get_value())>
            <label class="form-group-label" for=for_id_stored.get_value()>
                {label_stored.get_value()}
            </label>
            <div class="form-group-control">
                {children_stored.with_value(|c| c())}
            </div>
            {error_view}
        </div>
    }
}
