use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;

use crate::{
    meltdown::MeltDown,
    structs::{generated::files::File, vendored::services::storage::Storage},
};

pub struct ProcessCtx<'a> {
    pub storage: &'a Storage,
    pub bytes: Vec<u8>,
    pub file: &'a File,
}

#[async_trait]
pub trait FileProcessor: Send + Sync + 'static {
    fn applies(&self, mime: &str) -> bool;
    async fn process(&self, ctx: &ProcessCtx<'_>) -> Result<HashMap<String, String>, MeltDown>;
}

#[derive(Default, Clone)]
pub struct FileProcessorRegistry {
    pub(crate) inner: Vec<Arc<dyn FileProcessor>>,
}
