use leptos::prelude::*;

pub fn humanize_ms(ms: i64) -> String {
    if ms < 0 {
        return format!("-{}", humanize_ms(-ms));
    }
    let total_secs = ms / 1000;
    let days = total_secs / 86400;
    let hours = (total_secs % 86400) / 3600;
    let minutes = (total_secs % 3600) / 60;
    let secs = total_secs % 60;

    if days > 0 {
        if hours > 0 {
            format!("{}d {}h", days, hours)
        } else {
            format!("{}d", days)
        }
    } else if hours > 0 {
        if minutes > 0 {
            format!("{}h {}m", hours, minutes)
        } else {
            format!("{}h", hours)
        }
    } else if minutes > 0 {
        if secs > 0 {
            format!("{}m {}s", minutes, secs)
        } else {
            format!("{}m", minutes)
        }
    } else {
        format!("{}s", secs)
    }
}

#[component]
pub fn DurationCell(ms: i64, #[prop(optional, into)] class: String) -> impl IntoView {
    let text = humanize_ms(ms);
    view! {
        <span class=format!("duration {class}")>{text}</span>
    }
}

