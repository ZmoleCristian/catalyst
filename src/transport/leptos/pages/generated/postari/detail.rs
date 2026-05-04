use leptos::prelude::*;
use leptos::task::spawn_local;

use serde_json::Value;
use crate::meltdown::MeltDown;
use crate::structs::generated::postari::PostariPublic;
use crate::structs::vendored::leptos::{BreadcrumbItem, ButtonKind, PageLayout, RouteName, SkeletonVariant};
use crate::views::builders::DetailBuilder;
use crate::views::components::cells::crud::{pk_link_cell, epoch_seconds_long_cell};
use crate::views::components::{AppShell, AuthGuard, AuthGuardMode, Breadcrumb, Card, ConfirmDialog, ErrorBanner, LinkButton, PageShell, Skeleton};
#[cfg(target_arch = "wasm32")]
use crate::transport::leptos::data::generated::postari::load_postari_one;
use crate::transport::leptos::data::generated::postari::do_postari_delete;
#[cfg(target_arch = "wasm32")]
use crate::views::signals::use_topic_refetch;

#[component]
pub fn PostariDetailPage() -> impl IntoView {
    let params = leptos_router::hooks::use_params_map();
    let id_signal: Memo<i64> = Memo::new(move |_| match params.read().get("id") {
        Some(raw) => match raw.parse::<i64>() {
            Ok(n) => n,
            Err(parse_err) => {
                crate::cata_log!(Warning, format!("invalid :id route param: {}", parse_err));
                -1
            }
        },
        None => -1,
    });
    let item_signal: RwSignal<Option<::std::result::Result<PostariPublic, MeltDown>>> = RwSignal::new(None);
    let refetch: RwSignal<u32> = RwSignal::new(0);
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        let id = id_signal.get();
        if id < 0 { return; }
        use_topic_refetch(format!("postari:row:{}", id), refetch);
    });
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        let _tick = refetch.get(); // allow: track WS topic frames
        let id = id_signal.get();
        if id < 0 { return; }
        item_signal.set(None);
        spawn_local(async move {
            let result = load_postari_one(id).await;
            item_signal.set(Some(result));
        });
    });

    let edit_href_signal: Memo<String> = Memo::new(move |_| RouteName::ResourceEdit("postari", id_signal.get()).path().to_string());
    let delete_pending: RwSignal<bool> = RwSignal::new(false);
    let delete_error: RwSignal<Option<MeltDown>> = RwSignal::new(None);
    let list_path_for_nav = RouteName::ResourceList("postari").path().to_string();
    let on_delete_confirm = Callback::new(move |_| {
        if delete_pending.get_untracked() { return; }
        let id = id_signal.get_untracked();
        if id < 0 { return; }
        delete_pending.set(true);
        delete_error.set(None);
        let target = list_path_for_nav.clone();
        spawn_local(async move {
            let outcome = do_postari_delete(id).await;
            delete_pending.set(false);
            match outcome {
                Ok(()) => {
                    #[cfg(target_arch = "wasm32")]
                    {
                        let nav = leptos_router::hooks::use_navigate();
                        nav(&target, ::leptos_router::NavigateOptions::default());
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        drop(target);
                    }
                }
                Err(err) => {
                    err.log();
                    delete_error.set(Some(err));
                }
            }
        });
    });

    view! {
        <AuthGuard mode=AuthGuardMode::Required>
            <PageShell layout=PageLayout::Bleed>
                <AppShell title="Postari".to_string()>
                    <div class="crud-page__breadcrumb">
                        <Breadcrumb items=vec![
                            BreadcrumbItem { label: "Dashboard".to_string(), to: Some(RouteName::Dashboard) },
                            BreadcrumbItem { label: "Postari".to_string(), to: Some(RouteName::ResourceList("postari")) },
                            BreadcrumbItem { label: "Detail".to_string(), to: None },
                        ]/>
                    </div>
                    <div class="crud-toolbar">
                        <div>
                            <h2 class="crud-toolbar__title">{move || format!("Postari #{}", id_signal.get())}</h2>
                            <p class="crud-toolbar__subtitle">"Detail view"</p>
                        </div>
                        <div class="crud-toolbar__actions">
                            <LinkButton href={RouteName::ResourceList("postari").path().to_string()} kind=ButtonKind::Ghost>"Back"</LinkButton>
                            <LinkButton href=edit_href_signal.get() kind=ButtonKind::Secondary>"Edit"</LinkButton>
                            <LinkButton href="?dialog=confirm_delete".to_string() kind=ButtonKind::Danger>"Delete"</LinkButton>
                        </div>
                    </div>
                    <Card title=None>
                        {move || match item_signal.get() {
                            None => view! { <Skeleton variant=SkeletonVariant::Card/> }.into_any(),
                            Some(Ok(item)) => render_detail_item(item).into_any(),
                            Some(Err(err)) => view! { <ErrorBanner error=err/> }.into_any(),
                        }}
                    </Card>
                    {move || delete_error.get().map(|err| view! { <ErrorBanner error=err/> }.into_any())}
                    <ConfirmDialog name="confirm_delete" title="Delete Postari?".to_string() message="This action is permanent and cannot be undone.".to_string() confirm_label="Delete".to_string() on_confirm=on_delete_confirm/>
                </AppShell>
            </PageShell>
        </AuthGuard>
    }
}

fn render_detail_item(item: PostariPublic) -> impl IntoView {
    DetailBuilder::new(item)
        .label("created_at", "Created At")
        .label("id", "Id")
        .label("title", "Title")
        .label("updated_at", "Updated At")
        .label("user_id", "User Id")
        .formatter("created_at", |v: &Value| epoch_seconds_long_cell(v))
        .formatter("id", |v: &Value| pk_link_cell("postari", v))
        .formatter("updated_at", |v: &Value| epoch_seconds_long_cell(v))
        .into_view()
}
