//! Global topic -> subscribers registry for the Relay multiplexer.
//!
//! Keyed by topic string (e.g. `"orders:customer:42"`). Values are the set of
//! subscriber handles for connections currently listening on that topic. The
//! registry lives in app state (`Arc<Registry>`) and is shared across the
//! Axum router, the WS connection tasks, and model-layer publish sites.
//!
//! Backed by `dashmap` for concurrent reads during publish fan-out without
//! blocking subscribe/unsubscribe on the write side.

// Implemented in commit 2.
