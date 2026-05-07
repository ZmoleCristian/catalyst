use axum::Router;

use crate::Ctx;

pub type ApiTransform = Box<dyn FnOnce(Router<Ctx>) -> Router<Ctx> + Send>;

#[derive(Default)]
pub struct RouterExtensions {
    pub api_transform: Option<ApiTransform>,
}

impl RouterExtensions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_api_transform<F>(mut self, f: F) -> Self
    where
        F: FnOnce(Router<Ctx>) -> Router<Ctx> + Send + 'static,
    {
        self.api_transform = Some(Box::new(f));
        self
    }
}
