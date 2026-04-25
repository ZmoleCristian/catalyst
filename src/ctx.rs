
use diesel_async::pooled_connection::deadpool::{Object, Pool};
use diesel_async::AsyncPgConnection;

use crate::meltdown::*;
use crate::middleware::auth_middleware::SessionContext;

pub type CtxPool = Pool<AsyncPgConnection>;

#[derive(Clone)]
pub struct Ctx {
    pool: CtxPool,
    session: Option<SessionContext>,
    request_id: Option<String>,
}

impl Ctx {
    pub fn anonymous(pool: CtxPool) -> Self {
        Self { pool, session: None, request_id: None }
    }

    pub fn with_session(pool: CtxPool, session: SessionContext) -> Self {
        Self { pool, session: Some(session), request_id: None }
    }

    pub fn with_request_id(mut self, id: impl Into<String>) -> Self {
        self.request_id = Some(id.into());
        self
    }

    pub async fn conn(&self) -> Result<Object<AsyncPgConnection>, MeltDown> {
        self.pool
            .get()
            .await
            .map_err(|e| MeltDown::db_connection(format!("ctx: failed to get pool conn: {}", e)))
    }

    pub fn pool(&self) -> &CtxPool {
        &self.pool
    }

    pub fn session(&self) -> Option<&SessionContext> {
        self.session.as_ref()
    }

    pub fn require_session(&self) -> Result<&SessionContext, MeltDown> {
        self.session
            .as_ref()
            .ok_or_else(MeltDown::session_missing)
    }

    pub fn require_admin(&self) -> Result<(), MeltDown> {
        let session = self.require_session()?;
        if session.is_admin() {
            Ok(())
        } else {
            Err(MeltDown::insufficient_permissions())
        }
    }

    pub fn require_roles(&self, allowed: &[&str]) -> Result<(), MeltDown> {
        let session = self.require_session()?;
        if allowed.iter().any(|r| session.has_role(r)) {
            Ok(())
        } else {
            Err(MeltDown::insufficient_permissions())
        }
    }

    pub fn session_user_id(&self) -> Option<i32> {
        self.session.as_ref().map(|s| s.user.id)
    }

    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }
}
