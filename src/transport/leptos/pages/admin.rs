use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::custom::icons::IconKind;
use crate::structs::vendored::leptos::{IconSize, PageLayout};
use crate::views::components::generated::admin::AdminCrudMenu;
use crate::views::components::vendored::{topbar_auth_actions, AppShell, AuthGuard, AuthGuardMode, Card, Icon, PageShell};

import_crate_style!(style, "src/transport/leptos/pages/admin.module.scss");

#[component]
pub fn AdminPage() -> impl IntoView {
    view! {
        <AuthGuard mode=AuthGuardMode::AdminOnly>
            <PageShell layout=PageLayout::Bleed>
            <AppShell title="Admin".to_string() topbar_actions=topbar_auth_actions()>
                <div class=style::kpis>
                    <Card>
                        <div class=style::kpi>
                            <span class=style::kpi_icon>
                                <Icon kind=IconKind::Users size=IconSize::Lg/>
                            </span>
                            <span class=style::kpi_label>"Users"</span>
                            <strong class=style::kpi_value>"1,284"</strong>
                            <span class=style::kpi_delta>"+38 this week"</span>
                        </div>
                    </Card>
                    <Card>
                        <div class=style::kpi>
                            <span class=style::kpi_icon>
                                <Icon kind=IconKind::Activity size=IconSize::Lg/>
                            </span>
                            <span class=style::kpi_label>"Active sessions"</span>
                            <strong class=style::kpi_value>"217"</strong>
                            <span class=style::kpi_delta>"+4.2%"</span>
                        </div>
                    </Card>
                    <Card>
                        <div class=style::kpi>
                            <span class=style::kpi_icon>
                                <Icon kind=IconKind::AlertTriangle size=IconSize::Lg/>
                            </span>
                            <span class=style::kpi_label>"Failed logins (24h)"</span>
                            <strong class=style::kpi_value>"7"</strong>
                            <span class=style::kpi_delta data-trend="down">"-62%"</span>
                        </div>
                    </Card>
                    <Card>
                        <div class=style::kpi>
                            <span class=style::kpi_icon>
                                <Icon kind=IconKind::Server size=IconSize::Lg/>
                            </span>
                            <span class=style::kpi_label>"Storage used"</span>
                            <strong class=style::kpi_value>"42.7 GB"</strong>
                            <span class=style::kpi_delta>"+1.1 GB"</span>
                        </div>
                    </Card>
                </div>

                <Card title="Resources".to_string()>
                    <AdminCrudMenu/>
                </Card>
            </AppShell>
            </PageShell>
        </AuthGuard>
    }
}
