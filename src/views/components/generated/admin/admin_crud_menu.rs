use ::leptos::prelude::*;

/// Auto-emitted admin shortcut menu — one card per resource at
/// gen_level >= Pages, with direct links to its CRUD pages.
#[component]
pub fn AdminCrudMenu() -> impl IntoView {
    view! {
        <ul class="admin-crud-menu">
            <li class="admin-crud-menu__resource">
                <h3 class="admin-crud-menu__title">"Postari"</h3>
                <ul class="admin-crud-menu__actions">
                    <li><a class="admin-crud-menu__link" href="/postari">"List"</a></li>
                    <li><a class="admin-crud-menu__link" href="/postari/new">"+ New"</a></li>
                </ul>
            </li>
        </ul>
    }
}
