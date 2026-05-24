use leptos::prelude::*;

use crate::views::vendored::signals::session::use_session;

#[component]
pub fn AuthSwitch(authed: ChildrenFn, anon: ChildrenFn) -> impl IntoView {
    let session_signal = use_session().signal();
    let authed = StoredValue::new(authed);
    let anon = StoredValue::new(anon);
    move || match session_signal.get().is_some() {
        true => authed.with_value(|c| c()),
        false => anon.with_value(|c| c()),
    }
}
