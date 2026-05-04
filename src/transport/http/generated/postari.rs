use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Extension, Json, Router};
use crate::Ctx;
use crate::meltdown::MeltDown;
use crate::structs::list_query::{ListQuery, ListResponse};

use crate::flows::generated::postari as flow;
use crate::structs::generated::postari::{PostariPublic, PostariInsertable, PostariPatch};
use crate::structs::generated::validators::postari::{validate_postari_insertable, validate_postari_patch};

pub async fn list(
    Extension(ctx): Extension<Ctx>,
    params: ListQuery,
) -> Result<Json<ListResponse<PostariPublic>>, MeltDown> {
    let result = flow::list::run(&ctx, params).await?;
    Ok(Json(result))
}

pub async fn get_one(
    Extension(ctx): Extension<Ctx>,
    Path(id): Path<i64>,
) -> Result<Json<PostariPublic>, MeltDown> {
    let result = flow::get::run(&ctx, id).await?;
    Ok(Json(result))
}

pub async fn create(
    Extension(ctx): Extension<Ctx>,
    Json(input): Json<PostariInsertable>,
) -> Result<(StatusCode, Json<PostariPublic>), MeltDown> {
    validate_postari_insertable(&input)?;
    let result = flow::create::run(&ctx, input).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

pub async fn update(
    Extension(ctx): Extension<Ctx>,
    Path(id): Path<i64>,
    Json(patch): Json<PostariPatch>,
) -> Result<Json<PostariPublic>, MeltDown> {
    validate_postari_patch(&patch)?;
    let result = flow::update::run(&ctx, id, patch).await?;
    Ok(Json(result))
}

pub async fn delete_one(
    Extension(ctx): Extension<Ctx>,
    Path(id): Path<i64>,
) -> Result<StatusCode, MeltDown> {
    flow::delete::run(&ctx, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router<Ctx> {
    let mut router = Router::new();
    router = router.route("/", get(list).post(create));
    router = router.route("/:id", get(get_one).patch(update).delete(delete_one));
    router
}
