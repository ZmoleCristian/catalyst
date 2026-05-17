use leptos::prelude::*;

#[component]
pub fn PercentCell(
    value: f64,
    #[prop(default = 1)] decimals: u8,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let formatted = format!("{:.prec$}%", value, prec = decimals as usize);
    view! {
        <span class=format!("percent {class}")>{formatted}</span>
    }
}

