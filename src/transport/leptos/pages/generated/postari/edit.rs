use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::meltdown::MeltDown;
use crate::structs::generated::postari::PostariPublic;
use crate::structs::vendored::leptos::{BreadcrumbItem, ButtonKind, PageLayout, RouteName, SkeletonVariant};
use crate::views::components::{AppShell, AuthGuard, AuthGuardMode, Breadcrumb, Card, ErrorBanner, LinkButton, PageShell, Skeleton};
use crate::views::components::generated::forms::postari::PostariEditForm;
#[cfg(target_arch = "wasm32")]
use crate::transport::leptos::data::generated::postari::load_postari_one;

#[component]
pub fn PostariEditPage() -> impl IntoView {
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
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        let id = id_signal.get();
        if id < 0 { return; }
        item_signal.set(None);
        spawn_local(async move {
            let result = load_postari_one(id).await;
            item_signal.set(Some(result));
        });
    });

    let detail_href_signal: Memo<String> = Memo::new(move |_| RouteName::ResourceDetail("postari", id_signal.get()).path().to_string());

    view! {
        <AuthGuard mode=AuthGuardMode::Required>
            <PageShell layout=PageLayout::Bleed>
                <AppShell title="Edit Postari".to_string()>
                    <div class="crud-page__breadcrumb">
                        <Breadcrumb items=vec![
                            BreadcrumbItem { label: "Dashboard".to_string(), to: Some(RouteName::Dashboard) },
                            BreadcrumbItem { label: "Postari".to_string(), to: Some(RouteName::ResourceList("postari")) },
                            BreadcrumbItem { label: "Edit".to_string(), to: None },
                        ]/>
                    </div>
                    <div class="crud-toolbar">
                        <div>
                            <h2 class="crud-toolbar__title">{move || format!("Edit Postari #{}", id_signal.get())}</h2>
                            <p class="crud-toolbar__subtitle">"Update fields and save"</p>
                        </div>
                        <div class="crud-toolbar__actions">
                            <LinkButton href=detail_href_signal.get() kind=ButtonKind::Ghost>"Back"</LinkButton>
                            <LinkButton href={RouteName::ResourceList("postari").path().to_string()} kind=ButtonKind::Ghost>"Cancel"</LinkButton>
                        </div>
                    </div>
                    <Card title=Some("Details".to_string())>
                        {move || match item_signal.get() {
                            None => view! { <Skeleton variant=SkeletonVariant::Card/> }.into_any(),
                            Some(Ok(initial)) => view! { <PostariEditForm initial=initial/> }.into_any(),
                            Some(Err(err)) => view! { <ErrorBanner error=err/> }.into_any(),
                        }}
                    </Card>
                </AppShell>
            </PageShell>
        </AuthGuard>
    }
}
