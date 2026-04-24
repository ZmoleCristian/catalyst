//! Per-connection WebSocket handler.
//!
//! Each authenticated WS upgrade becomes one connection task that owns the
//! socket. Internally the socket is split into a sink and stream; two tasks
//! are spawned:
//!
//! - Inbound: read frames, decode `ClientMessage`, update the `Registry`
//!   (subscribe/unsubscribe) or respond to `ping`.
//! - Outbound: pull `ServerMessage`s from an mpsc channel and write them to
//!   the socket.
//!
//! On disconnect (either side closed), the connection removes itself from
//! every topic it subscribed to before exiting.
//!
//! Session hookup is minimal in this wave: the upgrade takes a `UserId`
//! parameter. Full session middleware integration lands after the sessions
//! wave merges.

// Implemented in commit 4.
