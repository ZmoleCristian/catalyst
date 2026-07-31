use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

use crate::{
    cfg,
    views::{
        components::{AppShell, NavProgress},
        pages::{AdminPage, DashboardPage, LoginPage, LogoutPage, NotFoundPage, ProfilePage, RegisterPage, UiKitPage, WelcomePage},
        vendored::{
            components::ToastHost,
            signals::{
                hydration::provide_hydration_store,
                nav::provide_nav_store,
                session::{provide_session_store, ssr_session_payload},
                theme::{provide_theme_store, ssr_theme_attr, theme_boot_script},
                toast::provide_toast_store,
            },
        },
    },
};

pub fn shell(options: leptos::prelude::LeptosOptions) -> impl IntoView {
    let base_path = cfg().base_path().to_string();
    let css_href = cfg().with_base(&format!("/pkg/{}.css", options.output_name.as_ref()));
    let session_payload = ssr_session_payload();
    let theme_attr = ssr_theme_attr();
    let theme_boot_payload = theme_boot_script();
    let brand_vars = brand_css_vars();
    view! {
        <!DOCTYPE html>
        <html lang="en" data-theme=theme_attr>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <script id="cata-session-boot" inner_html=session_payload></script>
                <script id="cata-theme-boot" inner_html=theme_boot_payload></script>
                <AutoReload options=options.clone() />
                <HydrationScripts options=options.clone() root=base_path.clone()/>
                <link id="leptos" rel="stylesheet" href=css_href/>
                <style id="cata-brand-vars" inner_html=brand_vars></style>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_session_store();
    provide_theme_store();
    provide_toast_store();
    provide_nav_store();
    provide_hydration_store();

    let app_name = cfg().app.name.clone();
    let base_path = cfg().base_path().to_string();
    view! {
        <Title text=app_name/>
        <Router base=base_path>
            <NavProgress/>
            <AppShell>
            <Routes fallback=NotFoundPage>
                <Route path=path!("/") view=WelcomePage/>
                <Route path=path!("/ui") view=UiKitPage/>
                <Route path=path!("/login") view=LoginPage/>
                <Route path=path!("/logout") view=LogoutPage/>
                <Route path=path!("/register") view=RegisterPage/>
                <Route path=path!("/dashboard") view=DashboardPage/>
                <Route path=path!("/profile") view=ProfilePage/>
                <Route path=path!("/admin") view=AdminPage/>
            </Routes>
            </AppShell>
            <ToastHost/>
        </Router>
    }
}

fn brand_css_vars() -> String {
    let brand = &cfg().brand;
    format!(":root{{--app-brand-hue:{};--app-brand-chroma:{};--app-accent-hue:{};}}", brand.brand_hue, brand.brand_chroma, brand.accent_hue)
}
