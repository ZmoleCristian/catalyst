use std::collections::HashMap;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::meltdown::MeltDown;
use crate::structs::generated::postari::{PostariPatch, PostariPublic};
use crate::structs::generated::validators::postari::validate_postari_patch;
use crate::structs::vendored::leptos::{ButtonKind, RouteName};
use crate::views::components::{Button, ErrorBanner, FieldError, LinkButton};
use crate::views::signals::dispatch_form_error;
use crate::views::signals::nav::use_blocking_navigate;
use crate::views::signals::toast;
use crate::transport::leptos::data::generated::postari::do_postari_update;

#[component]
pub fn PostariEditForm(initial: PostariPublic) -> impl IntoView {
    let row_id: i64 = initial.id.clone();
    let cancel_href = RouteName::ResourceDetail("postari", row_id.clone()).path().to_string();
    let navigate = StoredValue::new_local(use_blocking_navigate());

    let title: RwSignal<String> = RwSignal::new(initial.title.clone());
    let user_id: RwSignal<String> = RwSignal::new(initial.user_id.to_string());
    let pending: RwSignal<bool> = RwSignal::new(false);
    let last_error: RwSignal<Option<MeltDown>> = RwSignal::new(None);
    let field_errors: RwSignal<HashMap<String, String>> = RwSignal::new(HashMap::new());

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if pending.get_untracked() {
            return;
        }
        field_errors.update(|m| m.clear());
        last_error.set(None);
        let patch_result: ::std::result::Result<PostariPatch, MeltDown> = (|| -> ::std::result::Result<PostariPatch, MeltDown> {
            let title_val: String = title.get_untracked();
            let user_id_raw: String = user_id.get_untracked();
            let user_id_val: i64 = match user_id_raw.parse::<i64>() {
                Ok(v) => v,
                Err(parse_err) => return Err(MeltDown::validation_failed_field("user_id", format!("must be a number: {}", parse_err))),
            };
            Ok(PostariPatch {
                title: Some(title_val),
                user_id: Some(user_id_val),
            })
        })();
        let patch: PostariPatch = match patch_result {
            Ok(p) => p,
            Err(err) => {
                err.log();
                toast::error(err.user_message());
                dispatch_form_error(err, field_errors, last_error);
                return;
            }
        };
        match validate_postari_patch(&patch) {
            Ok(()) => {}
            Err(err) => {
                err.log();
                toast::error(err.user_message());
                dispatch_form_error(err, field_errors, last_error);
                return;
            }
        }
        pending.set(true);
        let captured_id = row_id.clone();
        spawn_local(async move {
            let outcome = do_postari_update(captured_id, patch).await;
            pending.set(false);
            match outcome {
                Ok(record) => {
                    toast::success("Postari saved.");
                    let path = RouteName::ResourceDetail("postari", record.id).path().to_string();
                    navigate.with_value(|nav| nav(&path));
                }
                Err(err) => {
                    err.log();
                    toast::error(err.user_message());
                    dispatch_form_error(err, field_errors, last_error);
                }
            }
        });
    };

    view! {
        <form class="crud-form postari-edit-form" on:submit=on_submit>
            <label class="crud-form__field">
                <span class="crud-form__label">"Title"</span>
                <input
                    type="text"
                    prop:value=move || title.get()
                    on:input=move |ev| title.set(event_target_value(&ev))
                />
            </label>
            <FieldError message=Signal::derive(move || field_errors.with(|m| m.get("title").cloned()))/>
            <label class="crud-form__field">
                <span class="crud-form__label">"User Id"</span>
                <input
                    type="text"
                    inputmode="numeric"
                    prop:value=move || user_id.get()
                    on:input=move |ev| user_id.set(event_target_value(&ev))
                />
            </label>
            <FieldError message=Signal::derive(move || field_errors.with(|m| m.get("user_id").cloned()))/>
            {move || last_error.get().map(|err| view! { <ErrorBanner error=err/> }.into_any())}
            <div class="crud-form__actions">
                <LinkButton href=cancel_href.clone() kind=ButtonKind::Ghost>"Cancel"</LinkButton>
                <Button kind=ButtonKind::Primary kind_attr="submit".to_string() disabled=Signal::derive(move || pending.get())>
                    {move || match pending.get() {
                        true => "Saving...",
                        false => "Save",
                    }}
                </Button>
            </div>
        </form>
    }
}
