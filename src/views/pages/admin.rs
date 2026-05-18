#![allow(non_snake_case)]

use leptos::prelude::*;

use crate::{
    structs::{
        icons::IconKind,
        vendored::leptos::{IconSize, PageLayout},
    },
    views::{
        components::DefaultAppShell,
        vendored::components::{AuthGuard, AuthGuardMode, Card, CardTitle, Icon, PageShell, Skeleton},
    },
};

#[component]
pub fn AdminPage() -> impl IntoView {
    view! {
        <AuthGuard mode=AuthGuardMode::AdminOnly>
            <PageShell layout=PageLayout::Bleed>
            <DefaultAppShell title="Admin">
                <div class="admin-kpis">
                    <Card>
                        <div class="admin-kpi">
                            <span class="admin-kpi-icon">
                                <Icon kind=IconKind::Users size=IconSize::Lg/>
                            </span>
                            <span class="admin-kpi-label">"Users"</span>
                            <strong class="admin-kpi-value">"1,284"</strong>
                            <span class="admin-kpi-delta">"+38 this week"</span>
                        </div>
                    </Card>
                    <Card>
                        <div class="admin-kpi">
                            <span class="admin-kpi-icon">
                                <Icon kind=IconKind::Activity size=IconSize::Lg/>
                            </span>
                            <span class="admin-kpi-label">"Active sessions"</span>
                            <strong class="admin-kpi-value">"217"</strong>
                            <span class="admin-kpi-delta">"+4.2%"</span>
                        </div>
                    </Card>
                    <Card>
                        <div class="admin-kpi">
                            <span class="admin-kpi-icon">
                                <Icon kind=IconKind::AlertTriangle size=IconSize::Lg/>
                            </span>
                            <span class="admin-kpi-label">"Failed logins (24h)"</span>
                            <strong class="admin-kpi-value">"7"</strong>
                            <span class="admin-kpi-delta" data-trend="down">"-62%"</span>
                        </div>
                    </Card>
                    <Card>
                        <div class="admin-kpi">
                            <span class="admin-kpi-icon">
                                <Icon kind=IconKind::Server size=IconSize::Lg/>
                            </span>
                            <span class="admin-kpi-label">"Storage used"</span>
                            <strong class="admin-kpi-value">"42.7 GB"</strong>
                            <span class="admin-kpi-delta">"+1.1 GB"</span>
                        </div>
                    </Card>
                </div>

                <Card><CardTitle text="Resources"/>
                    <Skeleton/>
                </Card>
            </DefaultAppShell>
            </PageShell>
        </AuthGuard>
    }
}
