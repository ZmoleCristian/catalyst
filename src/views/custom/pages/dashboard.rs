use leptos::prelude::*;
use stylance::import_crate_style;

use crate::structs::custom::icons::IconKind;
use crate::structs::vendored::leptos::{AlertKind, BadgeColor, Currency, IconSize, PageLayout, StatusKind};
use crate::views::custom::components::DefaultAppShell;
use crate::views::vendored::components::cells::{BadgeCell, MoneyCell, RelativeDateCell};
use crate::views::vendored::components::{Alert, AuthGuard, AuthGuardMode, Card, CardTitle, Icon, PageShell, StatusDot};

import_crate_style!(style, "src/views/custom/pages/dashboard.module.scss");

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
                <div class=style::grid>
                    <Card><CardTitle text="Members"/>
                        <div class=style::stat_row>
                            <span class=style::stat_icon>
                                <Icon kind=IconKind::Users size=IconSize::Md/>
                            </span>
                            <strong class=style::stat>"42"</strong>
                        </div>
                        <span class=style::stat_label>"active in the last 24h"</span>
                    </Card>
                    <Card><CardTitle text="Revenue"/>
                        <div class=style::stat_row>
                            <span class=style::stat_icon>
                                <Icon kind=IconKind::Money size=IconSize::Md/>
                            </span>
                            <strong class=style::stat>
                                <MoneyCell amount=128_400 currency=Currency::Usd/>
                            </strong>
                        </div>
                        <span class=style::stat_label>"this billing cycle"</span>
                    </Card>
                    <Card><CardTitle text="Status"/>
                        <StatusDot kind=StatusKind::Online label="API healthy".to_string()/>
                        <StatusDot kind=StatusKind::Online label="DB connected".to_string()/>
                        <StatusDot kind=StatusKind::Pending label="Background jobs".to_string()/>
                    </Card>
                </div>
                <Card><CardTitle text="Recent activity"/>
                    <ul class=style::feed>
                        <li class=style::feed_item>
                            <span class=style::feed_icon>
                                <Icon kind=IconKind::User size=IconSize::Sm/>
                            </span>
                            <BadgeCell text="signup".to_string() color=BadgeColor::Success/>
                            <span class=style::feed_text>"alex@catalyst.dev created an account"</span>
                            <span class=style::feed_time><RelativeDateCell value=now/></span>
                        </li>
                        <li class=style::feed_item>
                            <span class=style::feed_icon>
                                <Icon kind=IconKind::Money size=IconSize::Sm/>
                            </span>
                            <BadgeCell text="invoice".to_string() color=BadgeColor::Info/>
                            <span class=style::feed_text>"Powerplant Inc. paid $1,200.00"</span>
                            <span class=style::feed_time><RelativeDateCell value=two_hr_ago/></span>
                        </li>
                        <li class=style::feed_item>
                            <span class=style::feed_icon>
                                <Icon kind=IconKind::AlertTriangle size=IconSize::Sm/>
                            </span>
                            <BadgeCell text="warning".to_string() color=BadgeColor::Warning/>
                            <span class=style::feed_text>"Quota at 78% — consider scaling"</span>
                            <span class=style::feed_time><RelativeDateCell value=five_hr_ago/></span>
                        </li>
                    </ul>
                </Card>
            </DefaultAppShell>
            </PageShell>
        </AuthGuard>
    }
}
