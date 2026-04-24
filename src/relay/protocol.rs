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
//!
//! Framing: one JSON object per WebSocket text frame. No pipelining, no
//! framing inside frames.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A message from client to server.
///
/// Discriminated by the `"op"` field. Unknown ops are rejected at the
/// connection layer with a `ServerMessage::Error { reason: "unknown_op" }`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ClientMessage {
    /// Ask the server to subscribe this connection to `topic`. Server replies
    /// with `ServerMessage::Ack { topic }` on success or
    /// `ServerMessage::Error { topic: Some, reason }` on auth failure.
    Subscribe { topic: String },

    /// Ask the server to drop this connection's subscription to `topic`.
    /// Idempotent; unsubscribing from an unknown topic is silently accepted.
    Unsubscribe { topic: String },

    /// Keepalive. Server replies with `ServerMessage::Pong`.
    Ping,
}

/// A message from server to client.
///
/// Mixed framing on purpose (to match the spec):
/// - `Event` is `{"topic": "...", "event": {...}}` — no `"op"` field.
/// - Everything else carries an `"op"` discriminator.
///
/// Encoded via a serde `untagged` enum: `Event` is deserialized by its
/// distinctive shape, the others by their `"op"` tag.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ServerMessage {
    /// Event published to a subscribed topic. Payload shape is typed per
    /// primer-declared `WsEvents` enum, but the relay stays `Value` here so
    /// the protocol crate is resource-agnostic.
    Event {
        topic: String,
        #[serde(rename = "event")]
        payload: Value,
    },

    /// Tagged control frame. `"op"` discriminates the variant.
    Control(ControlFrame),
}

/// Control frames sent by the server alongside `Event` payloads.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ControlFrame {
    /// Positive acknowledgement of a `Subscribe` request.
    Ack { topic: String },

    /// Negative response; can reference a topic (subscribe failure) or be
    /// topic-less (malformed frame, unknown op).
    Error {
        #[serde(skip_serializing_if = "Option::is_none", default)]
        topic: Option<String>,
        reason: String,
    },

    /// Keepalive reply to a client `Ping`.
    Pong,
}

impl ServerMessage {
    /// Convenience constructor for `ControlFrame::Ack`.
    pub fn ack(topic: impl Into<String>) -> Self {
        ServerMessage::Control(ControlFrame::Ack { topic: topic.into() })
    }

    /// Convenience constructor for a topic-scoped error.
    pub fn error(topic: impl Into<String>, reason: impl Into<String>) -> Self {
        ServerMessage::Control(ControlFrame::Error {
            topic: Some(topic.into()),
            reason: reason.into(),
        })
    }

    /// Convenience constructor for a connection-level error (no topic).
    pub fn error_global(reason: impl Into<String>) -> Self {
        ServerMessage::Control(ControlFrame::Error {
            topic: None,
            reason: reason.into(),
        })
    }

    /// Convenience constructor for `ControlFrame::Pong`.
    pub fn pong() -> Self {
        ServerMessage::Control(ControlFrame::Pong)
    }

    /// Convenience constructor for an `Event` frame from an already-serialized
    /// JSON value. Callers that have a typed event value should serialize it
    /// with `serde_json::to_value` once and pass the result here.
    pub fn event(topic: impl Into<String>, payload: Value) -> Self {
        ServerMessage::Event {
            topic: topic.into(),
            payload,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn decodes_subscribe() {
        let m: ClientMessage =
            serde_json::from_str(r#"{"op":"subscribe","topic":"orders:customer:42"}"#).unwrap();
        match m {
            ClientMessage::Subscribe { topic } => assert_eq!(topic, "orders:customer:42"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn decodes_unsubscribe_and_ping() {
        let u: ClientMessage =
            serde_json::from_str(r#"{"op":"unsubscribe","topic":"x:y:z"}"#).unwrap();
        assert!(matches!(u, ClientMessage::Unsubscribe { .. }));
        let p: ClientMessage = serde_json::from_str(r#"{"op":"ping"}"#).unwrap();
        assert!(matches!(p, ClientMessage::Ping));
    }

    #[test]
    fn encodes_event_without_op_field() {
        let m = ServerMessage::event("orders:customer:42", json!({"type":"Changed"}));
        let s = serde_json::to_string(&m).unwrap();
        assert!(s.contains("\"topic\":\"orders:customer:42\""));
        assert!(s.contains("\"event\":{\"type\":\"Changed\"}"));
        assert!(!s.contains("\"op\""));
    }

    #[test]
    fn encodes_ack() {
        let s = serde_json::to_string(&ServerMessage::ack("x:y:1")).unwrap();
        assert!(s.contains("\"op\":\"ack\""));
        assert!(s.contains("\"topic\":\"x:y:1\""));
    }

    #[test]
    fn encodes_error_with_and_without_topic() {
        let s1 = serde_json::to_string(&ServerMessage::error("x", "forbidden")).unwrap();
        assert!(s1.contains("\"topic\":\"x\""));
        assert!(s1.contains("\"reason\":\"forbidden\""));
        let s2 = serde_json::to_string(&ServerMessage::error_global("unknown_op")).unwrap();
        assert!(!s2.contains("\"topic\""));
        assert!(s2.contains("\"reason\":\"unknown_op\""));
    }

    #[test]
    fn encodes_pong() {
        let s = serde_json::to_string(&ServerMessage::pong()).unwrap();
        assert_eq!(s, r#"{"op":"pong"}"#);
    }
}
