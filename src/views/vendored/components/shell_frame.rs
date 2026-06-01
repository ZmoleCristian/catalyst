use leptos::prelude::*;

use crate::views::vendored::components::slot::empty_slot;

#[component]
pub fn ShellFrame(
    #[prop(into)] data_authed: Signal<bool>,
    #[prop(into, default = Signal::derive(|| false))] data_bare: Signal<bool>,
    #[prop(default = empty_slot())] topbar_left: ChildrenFn,
    #[prop(default = empty_slot())] topbar_center: ChildrenFn,
    #[prop(default = empty_slot())] topbar_right: ChildrenFn,
    #[prop(default = empty_slot())] sidebar: ChildrenFn,
    #[prop(default = empty_slot())] footer: ChildrenFn,
    children: Children,
) -> impl IntoView {
    let topbar_left = StoredValue::new(topbar_left);
    let topbar_center = StoredValue::new(topbar_center);
    let topbar_right = StoredValue::new(topbar_right);
    let sidebar = StoredValue::new(sidebar);
    let footer = StoredValue::new(footer);
    let authed_attr = move || match data_authed.get() {
        true => "true",
        false => "false",
    };
    let bare_attr = move || match data_bare.get() {
        true => "true",
        false => "false",
    };
    view! {
        <div class="shell-frame" data-authed=authed_attr data-bare=bare_attr>
            <header class="shell-frame-topbar">
                <div class="shell-frame-topbar-left">{topbar_left.with_value(|c| c())}</div>
                <div class="shell-frame-topbar-center">{topbar_center.with_value(|c| c())}</div>
                <div class="shell-frame-topbar-right">{topbar_right.with_value(|c| c())}</div>
            </header>
            <aside class="shell-frame-sidebar">{sidebar.with_value(|c| c())}</aside>
            <main class="shell-frame-main">
                {children()}
                <footer class="shell-frame-footer">{footer.with_value(|c| c())}</footer>
            </main>
        </div>
    }
}
