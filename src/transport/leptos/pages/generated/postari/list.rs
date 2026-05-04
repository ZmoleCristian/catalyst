use leptos::prelude::*;

use serde_json::Value;
use crate::meltdown::MeltDown;
use crate::structs::generated::postari::{PostariPublic, PostariTableRow};
use crate::structs::list_query::ListResponse;
use crate::structs::vendored::leptos::{BreadcrumbItem, ButtonKind, PageLayout, RouteName, SkeletonVariant};
use crate::views::builders::TableBuilder;
use crate::views::components::cells::crud::{pk_link_cell, epoch_seconds_cell};
use crate::views::components::{AppShell, AuthGuard, AuthGuardMode, Breadcrumb, Card, EmptyState, ErrorBanner, LinkButton, PageShell, Pagination, Skeleton};
#[cfg(target_arch = "wasm32")]
use crate::transport::leptos::data::generated::postari::load_postari_list;
#[cfg(target_arch = "wasm32")]
use crate::views::signals::{use_topic_refetch, use_url_list_state};

#[component]
pub fn PostariListPage() -> impl IntoView {
    let items_signal: RwSignal<Option<::std::result::Result<ListResponse<PostariPublic>, MeltDown>>> = RwSignal::new(None);
    let refetch: RwSignal<u32> = RwSignal::new(0);
    #[cfg(target_arch = "wasm32")]
    use_topic_refetch("postari:list".to_string(), refetch);
    #[cfg(target_arch = "wasm32")]
    let list_state = use_url_list_state();
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        let _tick = refetch.get(); // allow: track WS topic frames
        let query = list_state.to_list_query();
        leptos::task::spawn_local(async move {
            let result = load_postari_list(query).await;
            items_signal.set(Some(result));
        });
    });

    view! {
        <AuthGuard mode=AuthGuardMode::Required>
            <PageShell layout=PageLayout::Bleed>
                <AppShell title="Postari".to_string()>
                    <div class="crud-page__breadcrumb">
                        <Breadcrumb items=vec![
                            BreadcrumbItem { label: "Dashboard".to_string(), to: Some(RouteName::Dashboard) },
                            BreadcrumbItem { label: "Postari".to_string(), to: None },
                        ]/>
                    </div>
                    <div class="crud-toolbar">
                        <div>
                            <h2 class="crud-toolbar__title">"Postari"</h2>
                            <p class="crud-toolbar__subtitle">"All postari records"</p>
                        </div>
                        <div class="crud-toolbar__actions">
                            <LinkButton href={RouteName::ResourceCreate("postari").path().to_string()} kind=ButtonKind::Primary>"+ New Postari"</LinkButton>
                        </div>
                    </div>
                    <Card title=None>
                        {move || match items_signal.get() {
                            None => view! { <Skeleton variant=SkeletonVariant::Card/> }.into_any(),
                            Some(Ok(items)) => render_list_items(items).into_any(),
                            Some(Err(err)) => view! { <ErrorBanner error=err/> }.into_any(),
                        }}
                    </Card>
                </AppShell>
            </PageShell>
        </AuthGuard>
    }
}

fn render_list_items(items: ListResponse<PostariPublic>) -> impl IntoView {
    let total_pages = items.total_pages;
    let current_page = items.page as u64;
    let rows: Vec<PostariTableRow> = items.items.into_iter().map(PostariTableRow::from).collect();
    let has_rows = !rows.is_empty();
    let rows_stored = StoredValue::new(rows);
    let new_href = RouteName::ResourceCreate("postari").path().to_string();
    let new_href_stored = StoredValue::new(new_href);
    view! {
        <Show
            when=move || has_rows
            fallback=move || view! { <EmptyState title="No postari yet".to_string() message="Click + New to add the first one.".to_string() action=Some(view! { <LinkButton href=new_href_stored.get_value() kind=ButtonKind::Primary>"+ New Postari"</LinkButton> }.into_any())/> }.into_any()
        >
            {move || rows_stored.with_value(|rs| TableBuilder::new(rs.clone())
                .formatter("created_at", |v: &Value| epoch_seconds_cell(v))
                .formatter("id", |v: &Value| pk_link_cell("postari", v))
                .formatter("updated_at", |v: &Value| epoch_seconds_cell(v))
                .empty_text("No postari.")
                .into_view())}
        </Show>
        <Pagination total_pages current_page/>
    }
}
