use crate::meltdown::MeltDown;
use crate::structs::generated::postari::{PostariPublic, PostariInsertable, PostariPatch};
use crate::structs::list_query::{ListQuery, ListResponse};

pub async fn load_postari_list(query: ListQuery) -> ::std::result::Result<ListResponse<PostariPublic>, MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ctx = ::leptos::prelude::expect_context::<crate::ctx::Ctx>();
        crate::flows::generated::postari::list::run(&ctx, query).await
    }
    #[cfg(target_arch = "wasm32")]
    {
        let path = format!("/api/postari?{}", query_to_query_string(&query));
        crate::transport::leptos::api_client::get_json(&path).await
    }
}

pub async fn load_postari_one(id: i64) -> ::std::result::Result<PostariPublic, MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ctx = ::leptos::prelude::expect_context::<crate::ctx::Ctx>();
        crate::flows::generated::postari::get::run(&ctx, id).await
    }
    #[cfg(target_arch = "wasm32")]
    {
        let path = format!("/api/postari/{}", id);
        crate::transport::leptos::api_client::get_json(&path).await
    }
}

pub async fn do_postari_create(input: PostariInsertable) -> ::std::result::Result<PostariPublic, MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ctx = ::leptos::prelude::expect_context::<crate::ctx::Ctx>();
        crate::flows::generated::postari::create::run(&ctx, input).await
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::transport::leptos::api_client::post_json("/api/postari", &input).await
    }
}

pub async fn do_postari_update(id: i64, patch: PostariPatch) -> ::std::result::Result<PostariPublic, MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ctx = ::leptos::prelude::expect_context::<crate::ctx::Ctx>();
        crate::flows::generated::postari::update::run(&ctx, id, patch).await
    }
    #[cfg(target_arch = "wasm32")]
    {
        let path = format!("/api/postari/{}", id);
        crate::transport::leptos::api_client::patch_json(&path, &patch).await
    }
}

pub async fn do_postari_delete(id: i64) -> ::std::result::Result<(), MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ctx = ::leptos::prelude::expect_context::<crate::ctx::Ctx>();
        crate::flows::generated::postari::delete::run(&ctx, id).await
    }
    #[cfg(target_arch = "wasm32")]
    {
        let path = format!("/api/postari/{}", id);
        crate::transport::leptos::api_client::delete(&path).await
    }
}

#[cfg(target_arch = "wasm32")]
fn query_to_query_string(query: &ListQuery) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(format!("page={}", query.page));
    parts.push(format!("page_size={}", query.page_size));
    for sort in &query.sort {
        let prefix = match sort.direction {
            crate::structs::list_query::SortDirection::Asc => "",
            crate::structs::list_query::SortDirection::Desc => "-",
        };
        parts.push(format!("sort={}{}", prefix, sort.column));
    }
    for (col, val) in &query.filter {
        parts.push(format!("filter[{}]={}", col, val));
    }
    parts.join("&")
}

