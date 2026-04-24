// Minimal logging implementation for Axum migration

#[macro_export]
macro_rules! cata_log {
    (Debug, $msg:expr) => {
        tracing::debug!("{}", $msg);
    };
    (Info, $msg:expr) => {
        tracing::info!("{}", $msg);
    };
    (Warning, $msg:expr) => {
        tracing::warn!("{}", $msg);
    };
    (Error, $msg:expr) => {
        tracing::error!("{}", $msg);
    };
    (Trace, $msg:expr) => {
        tracing::trace!("{}", $msg);
    };
}