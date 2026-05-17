use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;

use crate::{
    meltdown::MeltDown,
    structs::{vendored::file_rows::File, vendored::services::storage::Storage},
};

pub struct ProcessCtx<'a> {
    pub storage: &'a Storage,
    pub bytes: Vec<u8>,
    pub file: &'a File,
    pub canonical_path: &'a str,
}

pub struct ProcessOutput {
    pub canonical_size: i64,
    pub variants: HashMap<String, String>,
}

#[async_trait]
pub trait FileProcessor: Send + Sync + 'static {
    fn applies(&self, sniffed_mime: &str) -> bool;
    fn canonical_mime(&self) -> &'static str;
    fn canonical_ext(&self) -> &'static str;
    async fn process(&self, ctx: &ProcessCtx<'_>) -> Result<ProcessOutput, MeltDown>;
}

#[derive(Default, Clone)]
pub struct FileProcessorRegistry {
    pub(crate) inner: Vec<Arc<dyn FileProcessor>>,
}
