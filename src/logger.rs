// Minimal logging implementation for Axum migration.
//
// `cata_log!` dispatches to `#[track_caller]` wrapper fns so that
// `std::panic::Location::caller()` resolves to the user's call site rather
// than this file. The wrappers attach `src.file` / `src.line` as structured
// fields on the emitted tracing event.

#[track_caller]
pub fn log_debug(msg: impl AsRef<str>) {
    let loc = std::panic::Location::caller();
    tracing::debug!(src.file = loc.file(), src.line = loc.line(), "{}", msg.as_ref());
}

#[track_caller]
pub fn log_info(msg: impl AsRef<str>) {
    let loc = std::panic::Location::caller();
    tracing::info!(src.file = loc.file(), src.line = loc.line(), "{}", msg.as_ref());
}

#[track_caller]
pub fn log_warn(msg: impl AsRef<str>) {
    let loc = std::panic::Location::caller();
    tracing::warn!(src.file = loc.file(), src.line = loc.line(), "{}", msg.as_ref());
}

#[track_caller]
pub fn log_error(msg: impl AsRef<str>) {
    let loc = std::panic::Location::caller();
    tracing::error!(src.file = loc.file(), src.line = loc.line(), "{}", msg.as_ref());
}

#[track_caller]
pub fn log_trace(msg: impl AsRef<str>) {
    let loc = std::panic::Location::caller();
    tracing::trace!(src.file = loc.file(), src.line = loc.line(), "{}", msg.as_ref());
}

#[macro_export]
macro_rules! cata_log {
    (Debug, $msg:expr) => {
        $crate::logger::log_debug($msg)
    };
    (Info, $msg:expr) => {
        $crate::logger::log_info($msg)
    };
    (Warning, $msg:expr) => {
        $crate::logger::log_warn($msg)
    };
    (Error, $msg:expr) => {
        $crate::logger::log_error($msg)
    };
    (Trace, $msg:expr) => {
        $crate::logger::log_trace($msg)
    };
}
