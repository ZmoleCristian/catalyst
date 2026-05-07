use std::sync::{Arc, OnceLock};

use crate::{
    cata_log,
    meltdown::{MeltDown, MeltType},
    structs::vendored::services::file_processor::{FileProcessor, FileProcessorRegistry},
};

static REGISTRY: OnceLock<FileProcessorRegistry> = OnceLock::new();

impl FileProcessorRegistry {
    pub fn new() -> Self {
        Self { inner: Vec::new() }
    }

    pub fn register(&mut self, processor: Arc<dyn FileProcessor>) {
        self.inner.push(processor);
    }

    pub fn for_mime(&self, mime: &str) -> Vec<Arc<dyn FileProcessor>> {
        self.inner.iter().filter(|p| p.applies(mime)).cloned().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

pub fn install(registry: FileProcessorRegistry) -> Result<(), MeltDown> {
    match REGISTRY.set(registry) {
        Ok(()) => Ok(()),
        Err(returned) => {
            drop(returned);
            Err(MeltDown::new(MeltType::ConfigurationError, "FileProcessorRegistry already installed"))
        }
    }
}

pub fn registry() -> &'static FileProcessorRegistry {
    let Some(r) = REGISTRY.get() else {
        cata_log!(Error, "FileProcessorRegistry not installed — call services::vendored::file_processor::install() first");
        panic!("FileProcessorRegistry not installed");
    };
    r
}
