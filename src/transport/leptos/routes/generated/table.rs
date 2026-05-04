use ::leptos::prelude::*;
use ::leptos_router::NestedRoute;
use ::leptos_router::path;

use crate::transport::leptos::pages::generated::postari::create::PostariCreatePage;
use crate::transport::leptos::pages::generated::postari::detail::PostariDetailPage;
use crate::transport::leptos::pages::generated::postari::edit::PostariEditPage;
use crate::transport::leptos::pages::generated::postari::list::PostariListPage;

#[component(transparent)]
pub fn GeneratedRoutes() -> impl ::leptos_router::MatchNestedRoutes + ::core::clone::Clone + ::core::marker::Send + 'static {
    (
        NestedRoute::new(path!("/postari"), PostariListPage),
        NestedRoute::new(path!("/postari/new"), PostariCreatePage),
        NestedRoute::new(path!("/postari/:id/edit"), PostariEditPage),
        NestedRoute::new(path!("/postari/:id"), PostariDetailPage),
    )
}
