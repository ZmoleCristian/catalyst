use leptos::prelude::*;

use crate::structs::vendored::auth::SessionContext;

#[derive(Clone, Copy)]
pub struct SessionStore {
    inner: RwSignal<Option<SessionContext>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self { inner: RwSignal::new(None) }
    }

    pub fn with_session(session: SessionContext) -> Self {
        Self { inner: RwSignal::new(Some(session)) }
    }

    pub fn signal(&self) -> Signal<Option<SessionContext>> {
        self.inner.into()
    }

    pub fn authed_signal(&self) -> Signal<bool> {
        let inner = self.inner;
        Signal::derive(move || inner.get().is_some())
    }

    pub fn set(&self, session: SessionContext) {
        self.inner.set(Some(session));
    }

    pub fn clear(&self) {
        self.inner.set(None);
    }
}

impl Default for SessionStore {
    fn default() -> Self {
        Self::new()
    }
}
