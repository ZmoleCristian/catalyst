use std::sync::Arc;

use diesel_async::{
    pooled_connection::deadpool::{Object, Pool},
    scoped_futures::ScopedBoxFuture,
    AsyncConnection, AsyncPgConnection,
};

use crate::{
    meltdown::*,
    structs::{generated::UserRole, vendored::auth::SessionContext, vendored::ws::Registry},
};

pub type CtxPool = Pool<AsyncPgConnection>;

#[derive(Clone)]
pub struct Ctx {
    pool: CtxPool,
    session: Option<SessionContext>,
    request_id: Option<String>,
    relay: Option<Arc<Registry>>,
}

impl Ctx {
    pub fn anonymous(pool: CtxPool) -> Self {
        Self { pool, session: None, request_id: None, relay: None }
    }

    pub fn system(pool: CtxPool) -> Self {
        let session = SessionContext::new(0, 0, UserRole::Admin, "");
        Self {
            pool,
            session: Some(session),
            request_id: None,
            relay: None,
        }
    }

    pub fn with_session(pool: CtxPool, session: SessionContext) -> Self {
        Self {
            pool,
            session: Some(session),
            request_id: None,
            relay: None,
        }
    }

    pub fn reseat_session(&self, session: SessionContext) -> Self {
        Self {
            pool: self.pool.clone(),
            session: Some(session),
            request_id: self.request_id.clone(),
            relay: self.relay.clone(),
        }
    }

    pub fn with_relay(mut self, relay: Arc<Registry>) -> Self {
        self.relay = Some(relay);
        self
    }

    pub fn relay(&self) -> Option<&Arc<Registry>> {
        self.relay.as_ref()
    }

    pub fn publish<T: serde::Serialize>(&self, topic: &str, event: &T) {
        match self.relay.as_ref() {
            Some(r) => {
                let _sent = crate::transport::ws::vendored::publisher::publish(r, topic, event); // allow: fan-out count not actionable
            }
            None => {} // allow: no relay attached (fuses/jobs/tests) — silent no-op
        }
    }

    pub fn touch_row(&self, table: &str, id: i64) {
        self.publish(&format!("{}:row:{}", table, id), &::serde_json::Value::Null);
    }

    pub fn touch_list(&self, table: &str) {
        self.publish(&format!("{}:list", table), &::serde_json::Value::Null);
    }

    pub fn with_request_id(mut self, id: impl Into<String>) -> Self {
        self.request_id = Some(id.into());
        self
    }

    pub async fn conn(&self) -> Result<Object<AsyncPgConnection>, MeltDown> {
        self.pool.get().await.map_err(|e| MeltDown::db_connection(format!("ctx: failed to get pool conn: {}", e)))
    }

    pub async fn transaction<'a, T, F>(&self, f: F) -> Result<T, MeltDown>
    where
        F: for<'r> FnOnce(&'r mut AsyncPgConnection) -> ScopedBoxFuture<'a, 'r, Result<T, MeltDown>> + Send + 'a,
        T: Send + 'a,
    {
        let mut conn = self.conn().await?;
        AsyncConnection::transaction::<T, MeltDown, _>(&mut *conn, f).await
    }

    pub fn pool(&self) -> &CtxPool {
        &self.pool
    }

    pub fn session(&self) -> Option<&SessionContext> {
        self.session.as_ref()
    }

    pub fn require_session(&self) -> Result<&SessionContext, MeltDown> {
        self.session.as_ref().ok_or_else(MeltDown::session_missing)
    }

    pub fn role(&self) -> Option<UserRole> {
        self.session.as_ref().map(|s| s.role)
    }

    pub fn is_admin(&self) -> bool {
        self.role() == Some(UserRole::Admin)
    }

    pub fn require_role(&self, required: UserRole) -> Result<(), MeltDown> {
        if self.role() == Some(required) {
            Ok(())
        } else {
            Err(MeltDown::insufficient_permissions())
        }
    }

    pub fn require_admin(&self) -> Result<(), MeltDown> {
        self.require_role(UserRole::Admin)
    }

    pub fn require_any(&self, allowed: &[UserRole]) -> Result<(), MeltDown> {
        let role = self.role().ok_or_else(MeltDown::session_missing)?;
        if allowed.contains(&role) {
            Ok(())
        } else {
            Err(MeltDown::insufficient_permissions())
        }
    }

    pub fn session_user_id(&self) -> Option<i64> {
        self.session.as_ref().map(|s| s.user_id)
    }

    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }
}
