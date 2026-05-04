use leptos::prelude::*;

use crate::structs::vendored::auth::SessionContext;

#[derive(Clone, Copy)]
pub struct SessionStore {
    inner: RwSignal<Option<SessionContext>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::with_initial(None)
    }

    pub fn with_initial(initial: Option<SessionContext>) -> Self {
        Self { inner: RwSignal::new(initial) }
    }

    pub fn read(&self) -> Option<SessionContext> {
        self.inner.get()
    }

    pub fn peek(&self) -> Option<SessionContext> {
        self.inner.get_untracked()
    }

    pub fn set(&self, value: Option<SessionContext>) {
        self.inner.set(value);
    }
}

impl Default for SessionStore {
    fn default() -> Self {
        Self::new()
    }
}
