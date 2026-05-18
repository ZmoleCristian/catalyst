#![allow(non_snake_case)]

use chrono::{Duration, Utc};
use leptos::prelude::*;
use leptos_router::components::A;
use serde_json::json;

use crate::{
    structs::{
        icons::IconKind,
        vendored::{
            leptos::{AlertKind, BadgeColor, BoolVariant, BreadcrumbItem, Currency, DateFormat, DrawerSide, IconSize, PageLayout, RouteName, SkeletonVariant, StatusKind, StepItem, StepStatus, TabItem},
            validators::Validate,
            views::forms_demo::ContactFormDemo,
        },
    },
    views::{
        components::{Breadcrumb, DarkModeToggle, DocsShell},
        vendored::{
            components::{
                cells::{BadgeCell, BoolCell, DateCell, DurationCell, EmptyCell, EnumCell, JsonCell, MoneyCell, NumberCell, PercentCell, RelativeDateCell, TimeCell},
                Alert, AvatarCell, Card, CardTitle, ConfirmDialog, Drawer, EmptyState, FieldError, FormGroup, HelpText, Icon, InputGroup, LinkCell, NumberInput, PageShell, Skeleton, StatusDot, Stepper, Tabs,
                ValidatedInput,
            },
            signals::toast::use_toast,
        },
    },
};

#[component]
pub fn UiKitPage() -> impl IntoView {
    view! {
        <PageShell layout=PageLayout::Bleed>
            <DocsShell>
                <Header/>
                {TokensSection().into_any()}
                {IconsSection().into_any()}
                {ButtonsSection().into_any()}
                {FormsSection().into_any()}
                {FeedbackSection().into_any()}
                {InteractiveSection().into_any()}
                {LayoutSection().into_any()}
                {CellsSection().into_any()}
                {DialogsSection().into_any()}
            </DocsShell>
        </PageShell>
    }
}

#[component]
fn Header() -> impl IntoView {
    view! {
        <header class="ui-kit-page-head">
            <span class="ui-kit-page-kicker">"vendored components"</span>
            <h1 class="ui-kit-page-title">"UI kit"</h1>
            <p class="ui-kit-page-lede">
                "Every primitive your app needs — vendored, scoped via stylance, "
                "tokenised in OKLCH, lint-enforced. Replace this page when you ship; the components are yours."
            </p>
        </header>
    }
}

#[component]
fn TokensSection() -> impl IntoView {
    let colors = [
        ("Background", "--app-color-bg", "bg"),
        ("Surface", "--app-color-surface", "surface"),
        ("Foreground", "--app-color-fg", "fg"),
        ("Muted fg", "--app-color-fg-muted", "fg-muted"),
        ("Brand", "--app-color-brand", "brand"),
        ("Info", "--app-color-info", "info"),
        ("Success", "--app-color-success", "success"),
        ("Warning", "--app-color-warning", "warning"),
        ("Danger", "--app-color-danger", "danger"),
        ("Border", "--app-color-border-subtle", "border"),
    ];
    let scale = [
        ("xs", "--app-space-xs"),
        ("sm", "--app-space-sm"),
        ("md", "--app-space-md"),
        ("lg", "--app-space-lg"),
        ("xl", "--app-space-xl"),
        ("2xl", "--app-space-2xl"),
        ("3xl", "--app-space-3xl"),
    ];
    let typo = [
        ("2xs", "--app-fs-2xs"),
        ("xs", "--app-fs-xs"),
        ("sm", "--app-fs-sm"),
        ("md", "--app-fs-md"),
        ("lg", "--app-fs-lg"),
        ("xl", "--app-fs-xl"),
        ("2xl", "--app-fs-2xl"),
        ("3xl", "--app-fs-3xl"),
    ];
    view! {
        <section id="tokens" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Design tokens"</h2>
                <p class="ui-kit-section-lede">"OKLCH colors, rem-scaled spacing, fluid typography. Edit "<span class="ui-kit-code">"style/tokens.scss"</span>" — every component reflows."</p>
            </header>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Colors"</h3>
                <div class="ui-kit-swatch-grid">
                    {colors.iter().map(|(label, var, color_attr)| view! {
                        <div class="ui-kit-swatch">
                            <span class="ui-kit-swatch-chip" data-color=*color_attr></span>
                            <span class="ui-kit-swatch-label">{*label}</span>
                            <span class="ui-kit-swatch-var">{*var}</span>
                        </div>
                    }).collect_view()}
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Spacing"</h3>
                <div class="ui-kit-scale">
                    {scale.iter().map(|(label, var)| view! {
                        <div class="ui-kit-scale-row">
                            <span class="ui-kit-scale-token">{format!("space-{} ({})", label, var)}</span>
                            <span class="ui-kit-scale-bar" data-size=*label></span>
                        </div>
                    }).collect_view()}
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Typography"</h3>
                <div class="ui-kit-scale">
                    {typo.iter().map(|(label, var)| view! {
                        <div class="ui-kit-scale-row">
                            <span class="ui-kit-scale-token">{format!("fs-{} ({})", label, var)}</span>
                            <span class="ui-kit-scale-text" data-fs=*label>"The quick brown fox"</span>
                        </div>
                    }).collect_view()}
                </div>
            </div>
        </section>
    }
}

#[component]
fn IconsSection() -> impl IntoView {
    view! {
        <section id="icons" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Icons"</h2>
                <p class="ui-kit-section-lede">
                    "Inline SVG via "<span class="ui-kit-code">"icondata"</span>
                    ". Single source of truth: "
                    <span class="ui-kit-code">"src/structs/icons/icon_kind.rs"</span>
                    " (enum) + "
                    <span class="ui-kit-code">"src/views/components/icons/registry.rs"</span>
                    " (paths). Build-time "<span class="ui-kit-code">"LEPTOS:11"</span>
                    " bans raw icon-crate imports outside the registry — every consumer goes through "<span class="ui-kit-code">"IconKind"</span>"."
                </p>
            </header>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Sizes"</h3>
                <div class="ui-kit-demo-panel">
                    <div class="ui-kit-row">
                        <Icon kind=IconKind::Bolt size=IconSize::Xs/>
                        <Icon kind=IconKind::Bolt size=IconSize::Sm/>
                        <Icon kind=IconKind::Bolt size=IconSize::Md/>
                        <Icon kind=IconKind::Bolt size=IconSize::Lg/>
                        <Icon kind=IconKind::Bolt size=IconSize::Xl/>
                    </div>
                    <p class="ui-kit-note">"Sizes scale to "<span class="ui-kit-code">"var(--app-fs-*)"</span>" tokens — fluid at 4K, no hardcoded px."</p>
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Registry"</h3>
                <div class="ui-kit-icon-grid">
                    {IconKind::ALL.iter().map(|kind| {
                        let k = *kind;
                        view! {
                            <div class="ui-kit-icon-cell">
                                <Icon kind=k size=IconSize::Lg/>
                                <span class="ui-kit-icon-label">{k.name()}</span>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Inline with text"</h3>
                <div class="ui-kit-demo-panel">
                    <p>
                        <Icon kind=IconKind::Bell size=IconSize::Sm/>
                        " Heads up — icons sit inline with text via "
                        <span class="ui-kit-code">"vertical-align: -0.125em"</span>
                        " in icon.module.scss."
                    </p>
                    <button type="button" class="ui-kit-btn ui-kit-btn-primary">
                        <Icon kind=IconKind::Plus size=IconSize::Sm/>
                        " New thing"
                    </button>
                    <button type="button" class="ui-kit-btn ui-kit-btn-danger">
                        <Icon kind=IconKind::Trash size=IconSize::Sm/>
                        " Delete"
                    </button>
                </div>
            </div>
        </section>
    }
}

#[component]
fn ButtonsSection() -> impl IntoView {
    view! {
        <section id="buttons" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Buttons"</h2>
                <p class="ui-kit-section-lede">"Native "<span class="ui-kit-code">"<button>"</span>" elements styled by base.scss. Variants via local classes — extract to your own component when you ship."</p>
            </header>

            <div class="ui-kit-demo-panel">
                <div class="ui-kit-row">
                    <button type="button" class="ui-kit-btn ui-kit-btn-primary">"Primary"</button>
                    <button type="button" class="ui-kit-btn">"Secondary"</button>
                    <button type="button" class="ui-kit-btn ui-kit-btn-danger">"Danger"</button>
                    <button type="button" class="ui-kit-btn ui-kit-btn-ghost">"Ghost"</button>
                    <button type="button" class="ui-kit-btn ui-kit-btn-primary" disabled=true>"Disabled"</button>
                </div>
            </div>

            <div class="ui-kit-demo-panel">
                <p class="ui-kit-note">"Native (no class) — base.scss owns padding, border-radius, font-size scaling for 4K."</p>
                <div class="ui-kit-row">
                    <button type="button">"Native button"</button>
                    <input type="text" placeholder="Native input"/>
                </div>
            </div>
        </section>
    }
}

#[component]
fn FormsSection() -> impl IntoView {
    view! {
        <section id="forms" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Forms"</h2>
                <p class="ui-kit-section-lede">"FormGroup wraps label + control + error/help. InputGroup adds prefixes/suffixes."</p>
            </header>

            <div class="ui-kit-grid">
                <Card><CardTitle text="Basic fields"/>
                    <FormGroup label="Email".to_string() for_id="demo_email".to_string()>
                        <input id="demo_email" type="email" placeholder="you@catalyst.dev"/>
                        <HelpText>"We'll never spam you."</HelpText>
                    </FormGroup>
                    <FormGroup label="Password".to_string() for_id="demo_pw".to_string() error="Must contain a number".to_string()>
                        <input id="demo_pw" type="password" placeholder="************"/>
                    </FormGroup>
                    <FormGroup label="Bio".to_string() for_id="demo_bio".to_string()>
                        <textarea id="demo_bio" rows="3" placeholder="Tell us about yourself"></textarea>
                    </FormGroup>
                    <FormGroup label="Role".to_string() for_id="demo_role".to_string()>
                        <select id="demo_role">
                            <option>"Admin"</option>
                            <option>"Editor"</option>
                            <option>"Viewer"</option>
                        </select>
                    </FormGroup>
                </Card>

                <Card><CardTitle text="Input group"/>
                    <FormGroup label="Domain".to_string() for_id="demo_domain".to_string()>
                        <InputGroup prefix="https://".to_string() suffix=".catalyst.dev".to_string()>
                            <input id="demo_domain" type="text" placeholder="myproject"/>
                        </InputGroup>
                    </FormGroup>
                    <FormGroup label="Amount".to_string() for_id="demo_amt".to_string()>
                        <NumberInput id="demo_amt".to_string() prefix="$".to_string() suffix="USD".to_string() initial=42.0 step=1.0/>
                    </FormGroup>
                    <FormGroup label="Search".to_string() for_id="demo_search".to_string()>
                        <input id="demo_search" type="search" placeholder="Search anything…"/>
                    </FormGroup>
                </Card>

                <Card><CardTitle text="Standalone helpers"/>
                    <p class="ui-kit-note">"FieldError + HelpText — drop them anywhere a form needs feedback."</p>
                    <FieldError message="Field is required.".to_string()/>
                    <HelpText>"Use lowercase and dashes."</HelpText>
                </Card>

                <Card><CardTitle text="Validated form"/>
                    <p class="ui-kit-note">"One "<span class="ui-kit-code">"validate!"</span>" macro on a struct = same rules on FE keystroke and BE handler. Fields blur to mark touched, then re-validate on every input."</p>
                    <ValidatedFormDemo/>
                </Card>
            </div>
        </section>
    }
}

#[component]
fn ValidatedFormDemo() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let username = RwSignal::new(String::new());
    let age = RwSignal::new(String::new());
    let submit_error = RwSignal::new(String::new());
    let submit_ok = RwSignal::new(false);

    let on_submit = move |_| {
        let form = ContactFormDemo {
            email: email.get(),
            username: username.get(),
            age: age.get(),
        };
        match form.check() {
            Ok(()) => {
                submit_error.set(String::new());
                submit_ok.set(true);
            }
            Err(meltdown) => {
                submit_ok.set(false);
                submit_error.set(meltdown.user_message());
            }
        }
    };

    view! {
        <ValidatedInput
            label="Email".to_string()
            field="email".to_string()
            rules=ContactFormDemo::rules_for("email")
            value=email
            placeholder="you@example.com".to_string()
            input_type="email".to_string()/>
        <ValidatedInput
            label="Username".to_string()
            field="username".to_string()
            rules=ContactFormDemo::rules_for("username")
            value=username
            placeholder="lowercase, 3-20 chars".to_string()/>
        <ValidatedInput
            label="Age".to_string()
            field="age".to_string()
            rules=ContactFormDemo::rules_for("age")
            value=age
            placeholder="13 — 120".to_string()
            input_type="number".to_string()/>
        <button type="button" class="ui-kit-btn ui-kit-btn-primary" on:click=on_submit>
            "Submit (BE-side check)"
        </button>
        <FieldError message=submit_error/>
        {move || if submit_ok.get() {
            view! { <p class="ui-kit-note">"All fields valid. The same `check()` runs in the BE handler."</p> }.into_any()
        } else {
            view! { <span/> }.into_any()
        }}
    }
}

#[component]
fn FeedbackSection() -> impl IntoView {
    view! {
        <section id="feedback" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Feedback"</h2>
                <p class="ui-kit-section-lede">"Inline status, banners, skeletons, empty states."</p>
            </header>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Alerts"</h3>
                <Alert kind=AlertKind::Info dismissible=true>
                    <strong>"Heads up. "</strong>"This release reshuffled how flows declare retry policies."
                </Alert>
                <Alert kind=AlertKind::Success>
                    <strong>"Saved. "</strong>"Your changes are live."
                </Alert>
                <Alert kind=AlertKind::Warning>
                    <strong>"Take care. "</strong>"You're editing a published resource."
                </Alert>
                <Alert kind=AlertKind::Danger>
                    <strong>"Failed. "</strong>"Could not reach the upstream service."
                </Alert>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Status"</h3>
                <div class="ui-kit-row">
                    <StatusDot kind=StatusKind::Online label="Online".to_string()/>
                    <StatusDot kind=StatusKind::Pending label="Pending".to_string()/>
                    <StatusDot kind=StatusKind::Offline label="Offline".to_string()/>
                    <StatusDot kind=StatusKind::Error label="Error".to_string()/>
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Skeletons"</h3>
                <div class="ui-kit-demo-panel">
                    <div class="ui-kit-row">
                        <Skeleton variant=SkeletonVariant::Avatar/>
                        <Skeleton variant=SkeletonVariant::Button/>
                    </div>
                    <Skeleton variant=SkeletonVariant::Line/>
                    <Skeleton variant=SkeletonVariant::Card/>
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Empty state"</h3>
                <div class="ui-kit-demo-panel">
                    <EmptyState title="No projects yet".to_string() message="When you create one, it'll show up here.".to_string()/>
                </div>
            </div>
        </section>
    }
}

#[component]
fn LayoutSection() -> impl IntoView {
    let breadcrumbs = vec![
        BreadcrumbItem::linked("Home", RouteName::Welcome),
        BreadcrumbItem::linked("Settings", RouteName::Profile),
        BreadcrumbItem::current("UI Kit"),
    ];
    let tabs = vec![
        TabItem::new("overview", "Overview"),
        TabItem::new("activity", "Activity"),
        TabItem::new("members", "Members"),
        TabItem::new("billing", "Billing"),
    ];
    let steps = vec![
        StepItem::new("Account", StepStatus::Done),
        StepItem::new("Profile", StepStatus::Done),
        StepItem::new("Workspace", StepStatus::Active),
        StepItem::new("Invite", StepStatus::Pending),
        StepItem::new("Done", StepStatus::Pending),
    ];
    view! {
        <section id="layout" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Layout"</h2>
                <p class="ui-kit-section-lede">"Cards, breadcrumbs, tabs, steppers."</p>
            </header>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Cards"</h3>
                <div class="ui-kit-grid">
                    <Card><CardTitle text="Untitled card"/>
                        <p>"Cards are flexbox columns with token spacing — drop anything inside."</p>
                    </Card>
                    <Card><CardTitle text="Stats"/>
                        <div class="ui-kit-row">
                            <strong>"42K"</strong>
                            <span class="ui-kit-dim">"users"</span>
                        </div>
                    </Card>
                    <Card>
                        <p>"No-title variant."</p>
                    </Card>
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Breadcrumb"</h3>
                <div class="ui-kit-demo-panel">
                    <Breadcrumb items=breadcrumbs/>
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Tabs"</h3>
                <div class="ui-kit-demo-panel">
                    <Tabs items=tabs/>
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Stepper"</h3>
                <div class="ui-kit-demo-panel">
                    <Stepper items=steps/>
                </div>
            </div>

        </section>
    }
}

#[component]
fn CellsSection() -> impl IntoView {
    let now = Utc::now();
    let earlier = now - Duration::hours(3);
    let json_value = json!({
        "id": 42,
        "name": "Catalyst",
        "tags": ["rust", "leptos"],
        "active": true
    });
    view! {
        <section id="cells" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Cells"</h2>
                <p class="ui-kit-section-lede">"Display primitives for table rows / detail views. Date, money, percent, bool, badge, JSON, links, avatars."</p>
            </header>

            <table class="ui-kit-cell-table">
                <thead>
                    <tr>
                        <th>"Cell"</th>
                        <th>"Output"</th>
                        <th>"Notes"</th>
                    </tr>
                </thead>
                <tbody>
                    <tr><td>"DateCell"</td><td><DateCell value=now format=DateFormat::Long/></td><td class="ui-kit-dim">"chrono::DateTime<Utc>"</td></tr>
                    <tr><td>"DateCell — Short"</td><td><DateCell value=now format=DateFormat::Short/></td><td class="ui-kit-dim">"YYYY-MM-DD"</td></tr>
                    <tr><td>"TimeCell"</td><td><TimeCell value=now/></td><td class="ui-kit-dim">"HH:MM:SS"</td></tr>
                    <tr><td>"RelativeDateCell"</td><td><RelativeDateCell value=earlier/></td><td class="ui-kit-dim">"3 hours ago"</td></tr>
                    <tr><td>"DurationCell"</td><td><DurationCell ms=754_321/></td><td class="ui-kit-dim">"humanised ms"</td></tr>
                    <tr><td>"NumberCell"</td><td><NumberCell value=12_345.67 decimals=2/></td><td class="ui-kit-dim">"thousands separator"</td></tr>
                    <tr><td>"PercentCell"</td><td><PercentCell value=87.4 decimals=1/></td><td class="ui-kit-dim">""</td></tr>
                    <tr><td>"MoneyCell — USD"</td><td><MoneyCell amount=4242 currency=Currency::Usd/></td><td class="ui-kit-dim">"i64 minor units"</td></tr>
                    <tr><td>"MoneyCell — EUR"</td><td><MoneyCell amount=199_900 currency=Currency::Eur/></td><td class="ui-kit-dim">""</td></tr>
                    <tr><td>"BoolCell — Check"</td><td><BoolCell value=true variant=BoolVariant::Check/></td><td class="ui-kit-dim">""</td></tr>
                    <tr><td>"BoolCell — YesNo"</td><td><BoolCell value=false variant=BoolVariant::YesNo/></td><td class="ui-kit-dim">""</td></tr>
                    <tr><td>"BoolCell — Badge"</td><td><BoolCell value=true variant=BoolVariant::Badge/></td><td class="ui-kit-dim">""</td></tr>
                    <tr><td>"EmptyCell"</td><td><EmptyCell/></td><td class="ui-kit-dim">"em-dash placeholder"</td></tr>
                    <tr><td>"JsonCell"</td><td><JsonCell value=json_value collapsed=true/></td><td class="ui-kit-dim">"collapsed"</td></tr>
                    <tr><td>"LinkCell"</td><td><LinkCell to=RouteName::Dashboard text="Dashboard".to_string()/></td><td class="ui-kit-dim">""</td></tr>
                    <tr><td>"EnumCell"</td><td>
                        <EnumCell value=StatusKind::Online color=StatusKind::variant/>
                        " "
                        <EnumCell value=StatusKind::Pending color=StatusKind::variant/>
                        " "
                        <EnumCell value=StatusKind::Offline color=StatusKind::variant/>
                        " "
                        <EnumCell value=StatusKind::Error color=StatusKind::variant/>
                    </td><td class="ui-kit-dim">"generic Display + color fn"</td></tr>
                </tbody>
            </table>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Badges"</h3>
                <div class="ui-kit-row">
                    <BadgeCell text="Default".to_string() color=BadgeColor::Default/>
                    <BadgeCell text="Info".to_string() color=BadgeColor::Info/>
                    <BadgeCell text="Success".to_string() color=BadgeColor::Success/>
                    <BadgeCell text="Warning".to_string() color=BadgeColor::Warning/>
                    <BadgeCell text="Danger".to_string() color=BadgeColor::Danger/>
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Avatars"</h3>
                <div class="ui-kit-row">
                    <AvatarCell name="Ada Lovelace".to_string()/>
                    <AvatarCell name="Grace Hopper".to_string()/>
                    <AvatarCell name="Alan Turing".to_string()/>
                </div>
            </div>

        </section>
    }
}

#[component]
fn DialogsSection() -> impl IntoView {
    let on_confirm = Callback::new(|_| {});
    view! {
        <section id="dialogs" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Dialogs"</h2>
                <p class="ui-kit-section-lede">"URL-state driven — confirm/drawer mount permanently, body shows when "<span class="ui-kit-code">"?dialog=name"</span>" is set."</p>
            </header>

            <div class="ui-kit-demo-panel">
                <div class="ui-kit-row">
                    <A href="?dialog=demo_confirm" scroll=false>
                        <span class="ui-kit-btn ui-kit-btn-danger">"Open confirm"</span>
                    </A>
                    <A href="?dialog=demo_drawer" scroll=false>
                        <span class="ui-kit-btn ui-kit-btn-primary">"Open drawer"</span>
                    </A>
                </div>
                <p class="ui-kit-note">"Confirm + drawer mount permanently below this section, hidden until "<span class="ui-kit-code">"?dialog=…"</span>" is in the URL. Close by removing the param or clicking the overlay."</p>
            </div>

            <ConfirmDialog
                name="demo_confirm"
                title="Delete this thing?".to_string()
                message="This action is permanent. We don't soft-delete in canonical.".to_string()
                confirm_label="Yes, delete".to_string()
                on_confirm=on_confirm
            />

            <Drawer name="demo_drawer" side=DrawerSide::Right title="Drawer demo".to_string()>
                <p>"Drawer body. Slide-in panel for inline detail / settings without a route change."</p>
                <p class="ui-kit-note">"Close by removing "<span class="ui-kit-code">"?dialog"</span>" from URL or clicking the overlay."</p>
            </Drawer>
        </section>
    }
}

#[component]
fn InteractiveSection() -> impl IntoView {
    let toasts = use_toast();
    let fire_success = move |_| toasts.success("Saved. Your changes are live.");
    let fire_error = move |_| toasts.error("Boom. Could not reach upstream.");
    let fire_info = move |_| toasts.info("Heads up — something happened.");
    let fire_warning = move |_| toasts.warning("Careful, you're editing a published resource.");

    view! {
        <section id="interactive" class="ui-kit-section">
            <header class="ui-kit-section-head">
                <h2 class="ui-kit-section-title">"Interactive"</h2>
                <p class="ui-kit-section-lede">"Toast store, dark-mode toggle, and other stateful primitives. Auto-dismiss is 4s; click × to clear early."</p>
            </header>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Toasts"</h3>
                <div class="ui-kit-demo-panel">
                    <div class="ui-kit-row">
                        <button type="button" class="ui-kit-btn ui-kit-btn-primary" on:click=fire_success>"Success"</button>
                        <button type="button" class="ui-kit-btn ui-kit-btn-danger" on:click=fire_error>"Error"</button>
                        <button type="button" class="ui-kit-btn" on:click=fire_info>"Info"</button>
                        <button type="button" class="ui-kit-btn" on:click=fire_warning>"Warning"</button>
                    </div>
                    <p class="ui-kit-note">"Mounted globally via "<span class="ui-kit-code">"<ToastHost/>"</span>" in the app shell. Fire from any layer with "<span class="ui-kit-code">"use_toast().success(\"…\")"</span>"."</p>
                </div>
            </div>

            <div class="ui-kit-subsection">
                <h3 class="ui-kit-subsection-title">"Dark mode toggle"</h3>
                <div class="ui-kit-demo-panel">
                    <div class="ui-kit-row">
                        <DarkModeToggle/>
                    </div>
                    <p class="ui-kit-note">"Binary light/dark toggle. First load follows the OS via "<span class="ui-kit-code">"prefers-color-scheme"</span>"; choice then persists to a cookie and is applied to "<span class="ui-kit-code">"<html data-theme>"</span>" SSR-side."</p>
                </div>
            </div>
        </section>
    }
}
