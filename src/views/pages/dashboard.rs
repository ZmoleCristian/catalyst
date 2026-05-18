#![allow(non_snake_case)]

use leptos::prelude::*;

use crate::{
    structs::{
        icons::IconKind,
        vendored::leptos::{AlertKind, BadgeColor, Currency, IconSize, PageLayout, StatusKind},
    },
    views::{
        components::DefaultAppShell,
        vendored::components::{
            cells::{BadgeCell, MoneyCell, RelativeDateCell},
            Alert, AuthGuard, AuthGuardMode, Card, CardTitle, Icon, PageShell, StatusDot,
        },
    },
};

#[component]
pub fn DashboardPage() -> impl IntoView {
    let now = chrono::Utc::now();
    let two_hr_ago = now - chrono::Duration::hours(2);
    let five_hr_ago = now - chrono::Duration::hours(5);
    view! {
        <AuthGuard mode=AuthGuardMode::Required>
            <PageShell layout=PageLayout::Bleed>
            <DefaultAppShell title="Dashboard">
                <Alert kind=AlertKind::Info dismissible=true>
                    <strong>"Welcome aboard. "</strong>"This dashboard is a stub — replace its body with whatever your app needs."
                </Alert>
                <div class="dashboard-grid">
                    <Card><CardTitle text="Members"/>
                        <div class="dashboard-stat-row">
                            <span class="dashboard-stat-icon">
                                <Icon kind=IconKind::Users size=IconSize::Md/>
                            </span>
                            <strong class="dashboard-stat">"42"</strong>
                        </div>
                        <span class="dashboard-stat-label">"active in the last 24h"</span>
                    </Card>
                    <Card><CardTitle text="Revenue"/>
                        <div class="dashboard-stat-row">
                            <span class="dashboard-stat-icon">
                                <Icon kind=IconKind::Money size=IconSize::Md/>
                            </span>
                            <strong class="dashboard-stat">
                                <MoneyCell amount=128_400 currency=Currency::Usd/>
                            </strong>
                        </div>
                        <span class="dashboard-stat-label">"this billing cycle"</span>
                    </Card>
                    <Card><CardTitle text="Status"/>
                        <StatusDot kind=StatusKind::Online label="API healthy".to_string()/>
                        <StatusDot kind=StatusKind::Online label="DB connected".to_string()/>
                        <StatusDot kind=StatusKind::Pending label="Background jobs".to_string()/>
                    </Card>
                </div>
                <Card><CardTitle text="Recent activity"/>
                    <ul class="dashboard-feed">
                        <li class="dashboard-feed-item">
                            <span class="dashboard-feed-icon">
                                <Icon kind=IconKind::User size=IconSize::Sm/>
                            </span>
                            <BadgeCell text="signup".to_string() color=BadgeColor::Success/>
                            <span class="dashboard-feed-text">"alex@catalyst.dev created an account"</span>
                            <span class="dashboard-feed-time"><RelativeDateCell value=now/></span>
                        </li>
                        <li class="dashboard-feed-item">
                            <span class="dashboard-feed-icon">
                                <Icon kind=IconKind::Money size=IconSize::Sm/>
                            </span>
                            <BadgeCell text="invoice".to_string() color=BadgeColor::Info/>
                            <span class="dashboard-feed-text">"Powerplant Inc. paid $1,200.00"</span>
                            <span class="dashboard-feed-time"><RelativeDateCell value=two_hr_ago/></span>
                        </li>
                        <li class="dashboard-feed-item">
                            <span class="dashboard-feed-icon">
                                <Icon kind=IconKind::AlertTriangle size=IconSize::Sm/>
                            </span>
                            <BadgeCell text="warning".to_string() color=BadgeColor::Warning/>
                            <span class="dashboard-feed-text">"Quota at 78% — consider scaling"</span>
                            <span class="dashboard-feed-time"><RelativeDateCell value=five_hr_ago/></span>
                        </li>
                    </ul>
                </Card>
            </DefaultAppShell>
            </PageShell>
        </AuthGuard>
    }
}
