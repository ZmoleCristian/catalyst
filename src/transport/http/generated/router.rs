use axum::Router;
use crate::Ctx;

pub fn router() -> Router<Ctx> {
    let mut router = Router::new();
    router = router.nest("/postari", super::postari::router());
    router
}
