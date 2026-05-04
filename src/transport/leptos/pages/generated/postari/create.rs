use leptos::prelude::*;

use crate::structs::vendored::leptos::{BreadcrumbItem, ButtonKind, PageLayout, RouteName};
use crate::views::components::{AppShell, AuthGuard, AuthGuardMode, Breadcrumb, Card, LinkButton, PageShell};
use crate::views::components::generated::forms::postari::PostariCreateForm;

#[component]
pub fn PostariCreatePage() -> impl IntoView {
    view! {
        <AuthGuard mode=AuthGuardMode::Required>
            <PageShell layout=PageLayout::Bleed>
                <AppShell title="New Postari".to_string()>
                    <div class="crud-page__breadcrumb">
                        <Breadcrumb items=vec![
                            BreadcrumbItem { label: "Dashboard".to_string(), to: Some(RouteName::Dashboard) },
                            BreadcrumbItem { label: "Postari".to_string(), to: Some(RouteName::ResourceList("postari")) },
                            BreadcrumbItem { label: "New".to_string(), to: None },
                        ]/>
                    </div>
                    <div class="crud-toolbar">
                        <div>
                            <h2 class="crud-toolbar__title">"New Postari"</h2>
                            <p class="crud-toolbar__subtitle">"Create a new postari"</p>
                        </div>
                        <div class="crud-toolbar__actions">
                            <LinkButton href={RouteName::ResourceList("postari").path().to_string()} kind=ButtonKind::Ghost>"Cancel"</LinkButton>
                        </div>
                    </div>
                    <Card title=Some("Details".to_string())>
                        <PostariCreateForm/>
                    </Card>
                </AppShell>
            </PageShell>
        </AuthGuard>
    }
}
