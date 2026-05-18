use leptos::prelude::*;

#[component]
pub fn CardSpecs(items: Vec<(String, String)>, #[prop(optional, into)] class: String) -> impl IntoView {
    let cells = items
        .into_iter()
        .map(|(label, value)| {
            view! {
                <div class="card-spec-cell">
                    <span class="card-spec-label">{label}</span>
                    <span class="card-spec-value">{value}</span>
                </div>
            }
        })
        .collect::<Vec<_>>();
    view! { <div class=format!("card-specs {class}")>{cells}</div> }
}
