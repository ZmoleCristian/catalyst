#![cfg(not(target_arch = "wasm32"))]

use std::time::Duration;

use axum::http::HeaderMap;

use crate::{bootstrap::cfg, cata_log, crank::Crank, ctx::Ctx, routines};

pub fn resolve_request_ctx(base: &Ctx) -> Ctx {
    let parts = match leptos::context::use_context::<axum::http::request::Parts>() {
        Some(p) => p,
        None => return base.clone(),
    };
    let token = match cookie_token_from_headers(&parts.headers) {
        Some(t) => t,
        None => return base.clone(),
    };
    let pool = base.pool().clone();
    let session_opt = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let lookup_ctx = Ctx::anonymous(pool.clone());
            match Crank::backoff(2, Duration::from_millis(50))
                .run(|| routines::vendored::auth::resolve::run(&lookup_ctx, &token))
                .await
            {
                Ok(session) => Some(session),
                Err(err) => {
                    cata_log!(Debug, format!("ssr cookie session resolve failed: {}", err));
                    None
                }
            }
        })
    });
    match session_opt {
        Some(session) => base.reseat_session(session),
        None => base.clone(),
    }
}

fn cookie_token_from_headers(headers: &HeaderMap) -> Option<String> {
    let raw_value = headers.get(axum::http::header::COOKIE)?;
    let raw = match raw_value.to_str() {
        Ok(s) => s,
        Err(err) => {
            cata_log!(Debug, format!("ssr non-utf8 cookie header: {}", err));
            return None;
        }
    };
    for entry in raw.split(';') {
        let trimmed = entry.trim();
        let (name, value) = match trimmed.split_once('=') {
            Some(pair) => pair,
            None => continue,
        };
        if name == cfg().auth.session_cookie_name {
            let v = value.trim();
            if v.is_empty() {
                return None;
            }
            return Some(v.to_string());
        }
    }
    None
}
