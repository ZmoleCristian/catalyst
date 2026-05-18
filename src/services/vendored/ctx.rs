use std::sync::Arc;

use diesel_async::{
    pooled_connection::deadpool::{Object, Pool},
    scoped_futures::ScopedBoxFuture,
    AsyncConnection, AsyncPgConnection,
};

use crate::{
    meltdown::*,
    services::vendored::{session_hooks::validate_session, ws_publisher},
    structs::vendored::{auth::SessionContext, ws::Registry, UserRole},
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
        Self {
            pool,
            session: None,
            request_id: None,
            relay: None,
        }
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

    pub fn publish<T: serde::Serialize>(&self, topic: &str, event: &T) {
        match self.relay.as_ref() {
            Some(r) => {
                ws_publisher::publish(r, topic, event);
            }
            None => {}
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

    pub fn has_session(&self) -> bool {
        self.session.is_some()
    }

    pub fn require_session(&self) -> Result<&SessionContext, MeltDown> {
        let session = self.session.as_ref().ok_or_else(MeltDown::session_missing)?;
        match validate_session(session) {
            true => Ok(session),
            false => Err(MeltDown::new(MeltType::Forbidden, "session pending — onboarding required")),
        }
    }

    pub fn require_session_pending_ok(&self) -> Result<&SessionContext, MeltDown> {
        self.session.as_ref().ok_or_else(MeltDown::session_missing)
    }

    pub fn require_session_user_id(&self) -> Result<i64, MeltDown> {
        Ok(self.require_session()?.user_id)
    }

    pub fn current_user_matches(&self, id: i64) -> bool {
        match self.session.as_ref() {
            Some(s) => s.user_id == id,
            None => false,
        }
    }

    pub fn is_admin(&self) -> bool {
        match self.session.as_ref() {
            Some(s) => s.role == UserRole::Admin,
            None => false,
        }
    }

    pub fn require_role(&self, required: UserRole) -> Result<(), MeltDown> {
        let session = self.require_session()?;
        if session.role == required {
            Ok(())
        } else {
            Err(MeltDown::insufficient_permissions())
        }
    }

    pub fn require_admin(&self) -> Result<(), MeltDown> {
        self.require_role(UserRole::Admin)
    }

    pub fn require_any(&self, allowed: &[UserRole]) -> Result<(), MeltDown> {
        let session = self.require_session()?;
        if allowed.contains(&session.role) {
            Ok(())
        } else {
            Err(MeltDown::insufficient_permissions())
        }
    }
}
