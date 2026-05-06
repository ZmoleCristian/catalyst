use leptos::prelude::*;

use crate::structs::vendored::auth::SessionContext;
use crate::structs::vendored::leptos::{NavEntry, NavSection};
use crate::views::components::generated::nav::NAV_INVENTORY;
use crate::views::signals::vendored::session::use_session;

#[component]
pub fn AppNav() -> impl IntoView {
    let session_signal = use_session().signal();
    view! {
        <nav class="app-nav">
            {NAV_INVENTORY.iter().map(|section| render_section(section, session_signal)).collect_view()}
        </nav>
    }
}

fn render_section(section: &'static NavSection, session_signal: Signal<Option<SessionContext>>) -> impl IntoView {
    let visible = move || section_visible(section, session_signal.get().as_ref());
    view! {
        <Show when=visible fallback=|| ()>
            <section class="app-nav__section" data-section-key={section.key}>
                <h2 class="app-nav__heading">{section.label}</h2>
                <ul class="app-nav__list">
                    {section.entries.iter().map(|entry| render_entry(entry, session_signal)).collect_view()}
                </ul>
            </section>
        </Show>
    }
}

fn render_entry(entry: &'static NavEntry, session_signal: Signal<Option<SessionContext>>) -> impl IntoView {
    let visible = move || entry_visible(entry, session_signal.get().as_ref());
    view! {
        <Show when=visible fallback=|| ()>
            <li class="app-nav__item">
                <a class="app-nav__link" href={entry.path}>{entry.label}</a>
            </li>
        </Show>
    }
}

fn section_visible(section: &NavSection, session: Option<&SessionContext>) -> bool {
    role_match(section.roles, session)
}

fn entry_visible(entry: &NavEntry, session: Option<&SessionContext>) -> bool {
    role_match(entry.roles, session)
}

fn role_match(allowed: &[crate::structs::generated::UserRole], session: Option<&SessionContext>) -> bool {
    if allowed.is_empty() {
        return true;
    }
    match session {
        Some(s) => allowed.iter().any(|r| *r == s.role),
        None => false,
    }
}
