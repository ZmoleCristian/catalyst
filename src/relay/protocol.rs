//! Wire protocol between WS clients and the Relay server.
//!
//! Per `SPEC_RELAY.md`, the protocol is:
//!
//! ```text
//! client -> server:  {"op":"subscribe","topic":"orders:customer:42"}
//! client -> server:  {"op":"unsubscribe","topic":"orders:customer:42"}
//! client -> server:  {"op":"ping"}
//!
//! server -> client:  {"topic":"...","event":{...}}
//! server -> client:  {"op":"ack","topic":"..."}
//! server -> client:  {"op":"error","topic":"...","reason":"..."}
//! server -> client:  {"op":"pong"}
//! ```
//!
//! Topic strings follow `{resource}:{scope_kind}:{scope_value}`; typed
//! helpers (generated per primer) are the blessed way to build them.
//! This module stays stringly at the wire and lets codegen wrap it.

// Implemented in commit 3.
