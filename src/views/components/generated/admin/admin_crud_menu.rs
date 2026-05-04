use ::leptos::prelude::*;

/// Auto-emitted admin shortcut menu — one card per resource at
/// gen_level >= Pages, with direct links to its CRUD pages.
#[component]
pub fn AdminCrudMenu() -> impl IntoView {
    view! {
        <div class="admin-crud-menu admin-crud-menu--empty">
            <p>"No resources at gen_level >= Pages yet — run "<code>"blast migration"</code>" to scaffold one."</p>
        </div>
    }
}
