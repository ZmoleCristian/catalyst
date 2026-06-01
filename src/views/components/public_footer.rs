#![allow(non_snake_case)]

use leptos::prelude::*;

use crate::cfg;
use crate::structs::vendored::leptos::RouteName;

#[component]
pub fn PublicFooter() -> impl IntoView {
    let name = cfg().app.name.clone();
    let brand = &cfg().brand;
    let copyright = format!("© 2026 {name}");

    let phone = brand.phone.clone();
    let email = brand.email.clone();
    let address = brand.address.clone();
    let hours = brand.hours.clone();

    let socials = &brand.socials;
    let facebook = socials.facebook.clone();
    let instagram = socials.instagram.clone();
    let tiktok = socials.tiktok.clone();
    let youtube = socials.youtube.clone();

    view! {
        <footer class="public-footer-footer">
            <div class="public-footer-footer-row">
                <span class="public-footer-footer-brand">{copyright}</span>
                <nav class="public-footer-footer-links" aria-label="Footer">
                    <a href=RouteName::Welcome.path().to_string()>"Home"</a>
                    <a href=RouteName::Ui.path().to_string()>"UI kit"</a>
                </nav>
            </div>
            <div class="public-footer-footer-contact">
                {phone.map(|p| view! { <a class="public-footer-footer-contact-item" href=format!("tel:{p}")>{p.clone()}</a> })}
                {email.map(|e| view! { <a class="public-footer-footer-contact-item" href=format!("mailto:{e}")>{e.clone()}</a> })}
                {address.map(|a| view! { <span class="public-footer-footer-contact-item">{a}</span> })}
                {hours.map(|h| view! { <span class="public-footer-footer-contact-item">{h}</span> })}
            </div>
            <nav class="public-footer-footer-socials" aria-label="Social">
                {facebook.map(|u| view! { <a class="public-footer-footer-social" href=u rel="noopener" target="_blank">"Facebook"</a> })}
                {instagram.map(|u| view! { <a class="public-footer-footer-social" href=u rel="noopener" target="_blank">"Instagram"</a> })}
                {tiktok.map(|u| view! { <a class="public-footer-footer-social" href=u rel="noopener" target="_blank">"TikTok"</a> })}
                {youtube.map(|u| view! { <a class="public-footer-footer-social" href=u rel="noopener" target="_blank">"YouTube"</a> })}
            </nav>
        </footer>
    }
}
