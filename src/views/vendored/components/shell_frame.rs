use leptos::prelude::*;

use crate::views::vendored::components::slot::empty_slot;

#[component]
pub fn ShellFrame(
    #[prop(default = empty_slot())] topbar_left: ChildrenFn,
    #[prop(default = empty_slot())] topbar_right: ChildrenFn,
    #[prop(default = empty_slot())] sidebar: ChildrenFn,
    #[prop(default = empty_slot())] secondary: ChildrenFn,
    #[prop(default = empty_slot())] footer: ChildrenFn,
    children: Children,
) -> impl IntoView {
    let topbar_left = StoredValue::new(topbar_left);
    let topbar_right = StoredValue::new(topbar_right);
    let sidebar = StoredValue::new(sidebar);
    let secondary = StoredValue::new(secondary);
    let footer = StoredValue::new(footer);
    view! {
        <div class="shell-frame">
            <header class="shell-frame-topbar">
                <div class="shell-frame-topbar-left">{topbar_left.with_value(|c| c())}</div>
                <div class="shell-frame-topbar-right">{topbar_right.with_value(|c| c())}</div>
            </header>
            <aside class="shell-frame-sidebar">{sidebar.with_value(|c| c())}</aside>
            <div class="shell-frame-secondary">{secondary.with_value(|c| c())}</div>
            <div class="shell-frame-main">{children()}</div>
            <footer class="shell-frame-footer">{footer.with_value(|c| c())}</footer>
        </div>
    }
}
