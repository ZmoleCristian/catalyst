use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    extract::{ConnectInfo, Request},
    middleware::{from_fn, Next},
    response::{IntoResponse, Response},
    Router,
};

use crate::{bootstrap::cfg, meltdown::MeltDown, structs::vendored::services::rate_limit::RateLimit};

pub fn with_auth_rate_limit<S: Clone + Send + Sync + 'static>(router: Router<S>) -> Router<S> {
    let limiter: Arc<RateLimit> = Arc::new(RateLimit::new());
    router.layer(from_fn(move |ConnectInfo(addr): ConnectInfo<SocketAddr>, req: Request, next: Next| {
        let limiter = Arc::clone(&limiter);
        async move {
            let rl = cfg().rate_limit;
            let window = Duration::from_secs(rl.auth_window_secs);
            let key = format!("{}:{}", req.uri().path(), addr.ip());
            if !limiter.check_and_consume(&key, rl.auth_max, window) {
                return MeltDown::too_many_requests(window).into_response();
            }
            next.run(req).await
        }
    }))
}
