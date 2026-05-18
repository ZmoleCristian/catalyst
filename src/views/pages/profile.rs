#![allow(non_snake_case)]

use leptos::prelude::*;

use crate::{
    structs::vendored::leptos::{AvatarSize, BadgeColor, ButtonKind, PageLayout},
    views::{
        components::DefaultAppShell,
        vendored::{
            components::{cells::BadgeCell, AuthGuard, AuthGuardMode, AvatarCell, Button, Card, CardTitle, PageShell},
            signals::session::use_session,
        },
    },
};

#[component]
pub fn ProfilePage() -> impl IntoView {
    let session_signal = use_session().signal();
    let user_id = move || match session_signal.get() {
        Some(s) => s.user_id.to_string(),
        None => "—".to_string(),
    };
    let role = move || match session_signal.get() {
        Some(s) => format!("{:?}", s.role),
        None => "—".to_string(),
    };
    view! {
        <AuthGuard mode=AuthGuardMode::Required>
            <PageShell layout=PageLayout::Bleed>
            <DefaultAppShell title="Profile">
                <Card>
                    <div class="profile-identity">
                        <AvatarCell name="You".to_string() size=AvatarSize::Lg/>
                        <div class="profile-identity-meta">
                            <h3 class="profile-identity-name">"Your account"</h3>
                            <p class="profile-identity-email">"Manage your identity and security settings."</p>
                        </div>
                    </div>
                </Card>

                <Card><CardTitle text="Identity"/>
                    <div class="profile-section">
                        <div class="profile-row">
                            <span class="profile-label">"User ID"</span>
                            <span class="profile-value">{user_id}</span>
                        </div>
                        <div class="profile-row">
                            <span class="profile-label">"Role"</span>
                            <span class="profile-value">
                                <BadgeCell text=Signal::derive(role) color=BadgeColor::Info/>
                            </span>
                        </div>
                        <div class="profile-row">
                            <span class="profile-label">"Status"</span>
                            <span class="profile-value">
                                <BadgeCell text="Active".to_string() color=BadgeColor::Success/>
                            </span>
                        </div>
                    </div>
                </Card>

                <Card><CardTitle text="Security"/>
                    <p class="profile-identity-email">"Reset your password or revoke active sessions."</p>
                    <div class="profile-actions">
                        <Button kind=ButtonKind::Secondary>"Change password"</Button>
                        <Button kind=ButtonKind::Danger>"Revoke all sessions"</Button>
                    </div>
                </Card>
            </DefaultAppShell>
            </PageShell>
        </AuthGuard>
    }
}
