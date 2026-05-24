#![allow(non_snake_case)]

use leptos::prelude::*;

use crate::{
    structs::{
        icons::IconKind,
        vendored::leptos::{IconSize, PageLayout, RouteName},
    },
    views::{
        components::DocsShell,
        vendored::components::{Icon, Page},
    },
};

#[component]
pub fn WelcomePage() -> impl IntoView {
    view! {
        <Page title="Welcome" layout=PageLayout::Bleed>
            <DocsShell>
                <Hero/>
                <Features/>
            </DocsShell>
        </Page>
    }
}

#[component]
fn Hero() -> impl IntoView {
    view! {
        <section class="welcome-hero">
            <span class="welcome-hero-kicker">"opinionated full-stack rust"</span>
            <h1 class="welcome-hero-title">"Build a strict, typed monolith. Stop bikeshedding the stack."</h1>
            <p class="welcome-hero-lede">
                "Catalyst is the framework — Axum + Diesel + Leptos SSR + WebSockets, glued together with "
                "compile-enforced layer boundaries, opaque session auth, and a unified error type. "
                "Blast is the codegen tool that scaffolds resources, runs migrations, and drives the loop."
            </p>
            <div class="welcome-hero-cta">
                <a class="welcome-btn welcome-btn-primary" href={RouteName::Register.path().to_string()}>
                    "Get started"
                    <Icon kind=IconKind::ArrowRight size=IconSize::Sm/>
                </a>
                <a class="welcome-btn welcome-btn-ghost" href="/ui">
                    <Icon kind=IconKind::Palette size=IconSize::Sm/>
                    "Browse UI kit"
                </a>
            </div>
        </section>
    }
}

#[component]
fn Features() -> impl IntoView {
    let features: [(IconKind, &'static str, &'static str); 6] = [
        (
            IconKind::Layers,
            "Strict layered architecture",
            "structs / database / services / models / routines / flows / transport / views — each layer's imports are checked at compile time by build.rs. Cross-layer drift can't ship.",
        ),
        (
            IconKind::Code,
            "Schema-driven codegen",
            "SQL is the source of truth. Blast reads schema.rs + per-resource RON Primer files and emits structs, models, routines, flows, HTTP routes, validators, and Leptos pages.",
        ),
        (
            IconKind::Package,
            "One binary, one wasm bundle",
            "Same crate compiles native (SSR + axum) and to wasm (Leptos islands hydration). No separate frontend tree, no TS twin, no Tailwind.",
        ),
        (
            IconKind::Wrench,
            "MeltDown errors, Crank retries",
            "Unified error type with per-variant HTTP status mapping. Retries are explicit per flow via the Crank combinator — no hidden middleware magic.",
        ),
        (
            IconKind::Radio,
            "Relay WebSockets, Fuses jobs",
            "One multiplexed WebSocket per session for live updates. DB-backed flow-dispatched scheduler for background work. Both opinionated, no plugin system.",
        ),
        (
            IconKind::Palette,
            "OKLCH tokens + stylance",
            "Monolithic token file, per-component scss modules, lint-enforced. No raw px or hex outside the token file. Edit tokens.scss — every component reflows.",
        ),
    ];
    view! {
        <section class="welcome-features">
            <header class="welcome-features-head">
                <h2 class="welcome-features-title">"What you get"</h2>
                <p class="welcome-features-lede">
                    "Defaults are locked. Forking is the answer if you want different — every line of "
                    "every file is yours after `blast new`."
                </p>
            </header>
            <div class="welcome-features-grid">
                {features.iter().map(|(icon, title, body)| {
                    let icon = *icon;
                    view! {
                        <article class="welcome-feature-card">
                            <span class="welcome-feature-icon">
                                <Icon kind=icon size=IconSize::Lg/>
                            </span>
                            <h3 class="welcome-feature-title">{*title}</h3>
                            <p class="welcome-feature-body">{*body}</p>
                        </article>
                    }
                }).collect_view()}
            </div>
        </section>
    }
}
