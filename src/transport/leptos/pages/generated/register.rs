use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::meltdown::MeltDown;
use crate::structs::vendored::leptos::{ButtonKind, PageLayout, RegisterInput, RouteName};
use crate::views::components::{AuthCard, AuthCardAlt, AuthGuard, AuthGuardMode, Button, ErrorBanner, FormGroup, PageShell};
use crate::transport::leptos::data::auth::do_register;
use crate::views::signals::nav::use_blocking_navigate;
use crate::views::signals::session::use_session;
use crate::views::signals::toast::use_toast;

#[component]
pub fn RegisterPage() -> impl IntoView {
    let session_store = use_session();
    let toasts = use_toast();
    let navigate = StoredValue::new_local(use_blocking_navigate());

    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let first_name = RwSignal::new(String::new());
    let last_name = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let last_error: RwSignal<Option<MeltDown>> = RwSignal::new(None);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if pending.get_untracked() {
            return;
        }
        pending.set(true);
        last_error.set(None);
        let input = RegisterInput {
            email: email.get_untracked(),
            password: password.get_untracked(),
            first_name: first_name.get_untracked(),
            last_name: last_name.get_untracked(),
            phone: phone.get_untracked(),
        };
        spawn_local(async move {
            let result = do_register(input).await;
            pending.set(false);
            match result {
                Ok(session) => {
                    session_store.set(session);
                    toasts.success("Welcome.");
                    navigate.with_value(|nav| nav(RouteName::Dashboard.path().as_ref()));
                }
                Err(err) => {
                    err.log();
                    let msg: String = err.user_message();
                    toasts.error(msg);
                    last_error.set(Some(err));
                }
            }
        });
    };

    view! {
        <AuthGuard mode=AuthGuardMode::AnonOnly>
            <PageShell layout=PageLayout::Bleed>
            <AuthCard title="Create account".to_string() lede="One minute, then you're in.".to_string()>
                <form on:submit=on_submit>
                    <FormGroup label="First name".to_string() for_id="register_first_name".to_string()>
                        <input
                            id="register_first_name"
                            type="text"
                            autocomplete="given-name"
                            required=true
                            prop:value=move || first_name.get()
                            on:input=move |ev| first_name.set(event_target_value(&ev))
                        />
                    </FormGroup>
                    <FormGroup label="Last name".to_string() for_id="register_last_name".to_string()>
                        <input
                            id="register_last_name"
                            type="text"
                            autocomplete="family-name"
                            required=true
                            prop:value=move || last_name.get()
                            on:input=move |ev| last_name.set(event_target_value(&ev))
                        />
                    </FormGroup>
                    <FormGroup label="Email".to_string() for_id="register_email".to_string()>
                        <input
                            id="register_email"
                            type="email"
                            autocomplete="email"
                            required=true
                            prop:value=move || email.get()
                            on:input=move |ev| email.set(event_target_value(&ev))
                        />
                    </FormGroup>
                    <FormGroup label="Phone".to_string() for_id="register_phone".to_string()>
                        <input
                            id="register_phone"
                            type="tel"
                            autocomplete="tel"
                            required=true
                            prop:value=move || phone.get()
                            on:input=move |ev| phone.set(event_target_value(&ev))
                        />
                    </FormGroup>
                    <FormGroup label="Password".to_string() for_id="register_password".to_string()>
                        <input
                            id="register_password"
                            type="password"
                            autocomplete="new-password"
                            required=true
                            prop:value=move || password.get()
                            on:input=move |ev| password.set(event_target_value(&ev))
                        />
                    </FormGroup>
                    {move || last_error.get().map(|err| view! { <ErrorBanner error=err/> }.into_any())}
                    <Button kind=ButtonKind::Primary kind_attr="submit".to_string() full=true disabled=Signal::derive(move || pending.get())>
                        {move || match pending.get() {
                            true => "Creating…",
                            false => "Create account",
                        }}
                    </Button>
                </form>
                <AuthCardAlt>
                    "Already have an account? "
                    <a href={RouteName::Login.path().to_string()}>"Sign in"</a>
                </AuthCardAlt>
            </AuthCard>
            </PageShell>
        </AuthGuard>
    }
}
