//! WebSocket multiplexer + pub/sub. One connection per authenticated session;
//! many topics multiplexed over it.
//!
//! Per `SPEC_RELAY.md`, Relay is the runtime piece that:
//! - Accepts authenticated WebSocket upgrades.
//! - Parses typed client messages (`subscribe`, `unsubscribe`, `ping`).
//! - Maintains a per-process `Registry` mapping topic -> subscribers.
//! - Fans out server-side `publish(topic, event)` calls to all subscribers.
//!
//! There is **no replay buffer**. On reconnect, the client re-subscribes and
//! re-fetches state from the DB. This is intentional: DB > memory > FE state.
//!
//! Submodules:
//! - [`protocol`] — client/server message enums + serde framing.
//! - [`registry`] — global topic registry (dashmap-backed).
//! - [`connection`] — per-connection WS handler (upgrade + task fan-out).
//! - [`publisher`] — server-side `publish(topic, event)` entry point.
//!
//! Auth hookup (session extraction, `can_subscribe` dispatch) is stubbed in
//! this wave and takes a plain `UserId` parameter. Full session wiring lands
//! once the sessions wave is merged.

pub mod connection;
pub mod protocol;
pub mod publisher;
pub mod registry;
