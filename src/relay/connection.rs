//! Per-connection WebSocket handler.
//!
//! Each authenticated WS upgrade becomes one connection task that owns the
//! socket. Internally the socket is split into a sink and stream; two tasks
//! are spawned:
//!
//! - Inbound: read frames, decode `ClientMessage`, update the `Registry`
//!   (subscribe/unsubscribe) or respond to `ping`.
//! - Outbound: pull pre-encoded frames from an mpsc channel and write them
//!   to the socket.
//!
//! On disconnect (either side closed), the connection removes itself from
//! every topic it subscribed to before exiting.
//!
//! Session hookup is minimal in this wave: the upgrade takes a `UserId`
//! parameter. Full session middleware integration lands after the sessions
//! wave merges.
//!
//! Auth of individual `Subscribe` requests (the `can_subscribe` check per
//! `SPEC_RELAY.md`) is stubbed as `allow_all` and will be wired to the
//! primer-emitted `WsAuth` trait once that codegen lands.

use std::collections::HashSet;
use std::sync::Arc;

use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Response,
};
use futures_util::{sink::SinkExt, stream::StreamExt};
use tokio::sync::mpsc;

use super::protocol::{ClientMessage, ServerMessage};
use super::registry::{OutboundFrame, Registry, SubscriberHandle};

/// Placeholder user identifier for the in-flight connection.
///
/// Will be replaced by a richer `Ctx` (session + pool) once the sessions
/// wave merges. Kept as a newtype so call sites stay stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub i64);

/// Size of the per-connection outbound queue. When the queue fills, the
/// publisher's `try_send` drops the event for that subscriber (see
/// `publisher.rs`). Chosen to tolerate short network stalls without holding
/// state in memory.
pub const OUTBOUND_QUEUE_DEPTH: usize = 64;

/// Handle an authenticated WebSocket upgrade.
///
/// Takes the Axum upgrade, a resolved `UserId`, and the shared `Registry`.
/// Returns a `Response` that completes the handshake and detaches the socket
/// to [`handle_socket`].
pub fn handle_ws_upgrade(
    ws: WebSocketUpgrade,
    user_id: UserId,
    registry: Arc<Registry>,
) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, user_id, registry))
}

/// Own a live WebSocket for the duration of the session.
///
/// Splits the socket, spawns inbound and outbound tasks, and cleans up all
/// topic subscriptions on exit.
pub async fn handle_socket(socket: WebSocket, _user_id: UserId, registry: Arc<Registry>) {
    let (mut sink, mut stream) = socket.split();

    // One mpsc per connection. The publisher pushes `OutboundFrame`s here,
    // and the outbound task forwards them to the socket.
    let (tx, mut rx) = mpsc::channel::<OutboundFrame>(OUTBOUND_QUEUE_DEPTH);
    let subscriber_id = registry.next_id();
    let handle = SubscriberHandle {
        id: subscriber_id,
        sender: tx.clone(),
    };

    // Topics this connection has successfully subscribed to. Mirror of what
    // lives in the registry for this `subscriber_id`; used for bookkeeping
    // on unsubscribe and for the final cleanup pass.
    let mut subscriptions: HashSet<String> = HashSet::new();

    // Spawn the outbound task. It exits when the mpsc closes or the socket
    // write fails.
    let outbound = tokio::spawn(async move {
        while let Some(frame) = rx.recv().await {
            if sink.send(Message::Text(frame)).await.is_err() {
                break;
            }
        }
    });

    // Inbound loop runs on this task.
    while let Some(msg) = stream.next().await {
        let msg = match msg {
            Ok(m) => m,
            Err(_) => break,
        };
        match msg {
            Message::Text(text) => {
                match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(ClientMessage::Subscribe { topic }) => {
                        if !allow_all(&topic) {
                            let _ = send_frame(&tx, ServerMessage::error(&topic, "forbidden"))
                                .await;
                            continue;
                        }
                        registry.subscribe(topic.clone(), handle.clone());
                        subscriptions.insert(topic.clone());
                        let _ = send_frame(&tx, ServerMessage::ack(topic)).await;
                    }
                    Ok(ClientMessage::Unsubscribe { topic }) => {
                        registry.unsubscribe(&topic, subscriber_id);
                        subscriptions.remove(&topic);
                    }
                    Ok(ClientMessage::Ping) => {
                        let _ = send_frame(&tx, ServerMessage::pong()).await;
                    }
                    Err(_) => {
                        let _ =
                            send_frame(&tx, ServerMessage::error_global("malformed_frame")).await;
                    }
                }
            }
            Message::Ping(payload) => {
                // Axum's underlying tungstenite auto-replies to protocol-level
                // pings; echo here only if we want to observe them. No-op.
                let _ = payload;
            }
            Message::Pong(_) => {}
            Message::Binary(_) => {
                let _ = send_frame(&tx, ServerMessage::error_global("binary_not_supported")).await;
            }
            Message::Close(_) => break,
        }
    }

    // Cleanup: drop every subscription this connection held, then close the
    // mpsc (letting the outbound task drain and exit).
    registry.unsubscribe_all(subscriber_id);
    subscriptions.clear();
    drop(tx);
    let _ = outbound.await;
}

/// Encode a `ServerMessage` and enqueue it. Returns `Err(())` if the
/// connection's outbound queue is full or closed.
async fn send_frame(
    tx: &mpsc::Sender<OutboundFrame>,
    msg: ServerMessage,
) -> Result<(), ()> {
    let encoded = serde_json::to_string(&msg).map_err(|_| ())?;
    tx.send(encoded).await.map_err(|_| ())
}

/// Placeholder subscription-authorization hook.
///
/// The spec requires a `WsAuth::can_subscribe` impl per WS-enabled primer.
/// Until primer codegen is wired in, every subscription is accepted. Replace
/// with a dispatcher that looks up the topic's `can_subscribe` by resource
/// prefix once the primer layer lands.
fn allow_all(_topic: &str) -> bool {
    true
}
