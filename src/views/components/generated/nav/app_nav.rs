use ::leptos::prelude::*;

#[component]
pub fn AppNav() -> impl IntoView {
    view! {
        <nav class="app-nav">
            <section class="app-nav__section" data-section-key="main">
                <h2 class="app-nav__heading">"Main"</h2>
                <ul class="app-nav__list">
                    <li class="app-nav__item"><a class="app-nav__link" href="/dashboard">"Dashboard"</a></li>
                    <li class="app-nav__item"><a class="app-nav__link" href="/profile">"Profile"</a></li>
                </ul>
            </section>
            <section class="app-nav__section" data-section-key="resources">
                <h2 class="app-nav__heading">"Resources"</h2>
                <ul class="app-nav__list">
                    <li class="app-nav__item"><a class="app-nav__link" href="/postari">"Postari"</a></li>
                </ul>
            </section>
        </nav>
    }
}
