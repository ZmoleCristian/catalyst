#![allow(non_snake_case)]

use leptos::{prelude::*, task::spawn_local};

use crate::{
    structs::vendored::leptos::RouteName,
    views::{
        data::auth::do_logout,
        vendored::{
            components::{AuthGuard, AuthGuardMode, ErrorBanner, PageLayout, Page},
            signals::{nav::use_blocking_navigate, session::use_session, toast::use_toast},
        },
    },
};

#[component]
pub fn LogoutPage() -> impl IntoView {
    let session_store = use_session();
    let toasts = use_toast();
    let navigate = StoredValue::new_local(use_blocking_navigate());
    let last_error = RwSignal::new(None);

    Effect::new(move |_| {
        spawn_local(async move {
            match do_logout().await {
                Ok(()) => {
                    session_store.clear();
                    toasts.success("Signed out.");
                    navigate.with_value(|nav| nav(RouteName::Welcome.path().as_ref()));
                }
                Err(err) => {
                    let msg: String = format!("{}", err);
                    toasts.error(msg);
                    last_error.set(Some(err));
                }
            }
        });
    });

    view! {
        <AuthGuard mode=AuthGuardMode::Public>
            <Page title="Signing out" layout=PageLayout::Cards>
                <h1>"Signing out…"</h1>
                {move || last_error.get().map(|err| view! { <ErrorBanner error=err/> }.into_any())}
            </Page>
        </AuthGuard>
    }
}
