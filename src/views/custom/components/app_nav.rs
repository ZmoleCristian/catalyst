use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::structs::vendored::auth::SessionContext;
use crate::structs::vendored::leptos::{IconSize, NavEntry, NavSection};
use crate::views::custom::components::nav_inventory::NAV_INVENTORY;
use crate::views::vendored::components::Icon;
use crate::views::vendored::signals::session::use_session;

#[component]
pub fn AppNav() -> impl IntoView {
    let session_signal = use_session().signal();
    let pathname = use_location().pathname;
    let active_path = Memo::new(move |_| pick_active(NAV_INVENTORY, &pathname.get()));
    view! {
        <nav class="app-nav">
            {NAV_INVENTORY.iter().map(|section| render_section(section, session_signal, active_path)).collect_view()}
        </nav>
    }
}

fn render_section(
    section: &'static NavSection,
    session_signal: Signal<Option<SessionContext>>,
    active_path: Memo<Option<&'static str>>,
) -> impl IntoView {
    let visible = move || section_visible(section, session_signal.get().as_ref());
    view! {
        <Show when=visible fallback=|| ()>
            <section class="app-nav__section" data-section-key={section.key}>
                <h2 class="app-nav__heading">{section.label}</h2>
                <ul class="app-nav__list">
                    {section.entries.iter().map(|entry| render_entry(entry, session_signal, active_path)).collect_view()}
                </ul>
            </section>
        </Show>
    }
}

fn render_entry(
    entry: &'static NavEntry,
    session_signal: Signal<Option<SessionContext>>,
    active_path: Memo<Option<&'static str>>,
) -> impl IntoView {
    let visible = move || entry_visible(entry, session_signal.get().as_ref());
    let aria_current = move || match active_path.get() == Some(entry.path) {
        true => "page",
        false => "",
    };
    let icon = entry.icon;
    view! {
        <Show when=visible fallback=|| ()>
            <li class="app-nav__item">
                <a class="app-nav__link" href={entry.path} aria-current=aria_current>
                    {match icon {
                        Some(kind) => view! { <Icon kind=kind size=IconSize::Sm/> }.into_any(),
                        None => ().into_any(),
                    }}
                    <span>{entry.label}</span>
                </a>
            </li>
        </Show>
    }
}

fn pick_active(sections: &'static [NavSection], current: &str) -> Option<&'static str> {
    let mut best: Option<&'static str> = None;
    for section in sections {
        for entry in section.entries {
            if !path_matches(current, entry.path) {
                continue;
            }
            let longer = match best {
                None => true,
                Some(prev) => entry.path.len() > prev.len(),
            };
            if longer {
                best = Some(entry.path);
            }
        }
    }
    best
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

fn path_matches(current: &str, entry: &str) -> bool {
    match current == entry {
        true => true,
        false => current.starts_with(entry) && current.as_bytes().get(entry.len()) == Some(&b'/'),
    }
}
