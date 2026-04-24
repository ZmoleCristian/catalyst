//! Server-side publish entry point.
//!
//! Called from the model layer after a successful DB commit:
//!
//! ```ignore
//! relay::publish(&registry, topic, OrderEvent::Changed(order.into_public()));
//! ```
//!
//! Looks up every subscriber currently attached to `topic`, serializes the
//! event once, and pushes the resulting `ServerMessage::Event` frame onto
//! each subscriber's outbound mpsc channel. Slow consumers drop events via
//! `try_send`; there is no per-topic buffering by design.

// Implemented in commit 5.
