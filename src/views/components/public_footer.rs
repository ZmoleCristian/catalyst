#![allow(non_snake_case)]

use leptos::prelude::*;

use crate::cfg;
use crate::structs::vendored::leptos::RouteName;

#[component]
pub fn PublicFooter() -> impl IntoView {
    let brand = cfg().app.name.clone();
    let copyright = format!("© 2026 {brand}");
    view! {
        <footer class="public-footer-footer">
            <div class="public-footer-footer-row">
                <span class="public-footer-footer-brand">{copyright}</span>
                <nav class="public-footer-footer-links" aria-label="Footer">
                    <a href=RouteName::Welcome.path().to_string()>"Home"</a>
                    <a href=RouteName::Ui.path().to_string()>"UI kit"</a>
                </nav>
            </div>
        </footer>
    }
}
