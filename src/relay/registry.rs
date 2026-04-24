//! Global topic -> subscribers registry for the Relay multiplexer.
//!
//! Keyed by topic string (e.g. `"orders:customer:42"`). Values are the set of
//! subscriber handles for connections currently listening on that topic. The
//! registry lives in app state (`Arc<Registry>`) and is shared across the
//! Axum router, the WS connection tasks, and model-layer publish sites.
//!
//! Backed by `dashmap` for concurrent reads during publish fan-out without
//! blocking subscribe/unsubscribe on the write side.
//!
//! Per `SPEC_RELAY.md`, topics are opaque strings on the wire; typed helpers
//! (generated per primer) wrap them. The registry treats them as keys only.
//!
//! No replay buffer: unsubscribe or disconnect drops state. On reconnect the
//! client re-subscribes and re-fetches state from the DB.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use dashmap::DashMap;
use tokio::sync::mpsc;

/// Topic name on the wire. Opaque string; structure is enforced at the edges
/// (primer-generated typed topic helpers build these).
pub type Topic = String;

/// Unique identifier for a subscriber within the registry. Monotonic within
/// the process; never reused. Used to unsubscribe exactly the handle that
/// subscribed without touching siblings on the same topic.
pub type SubscriberId = u64;

/// A pre-encoded server frame ready to be written to a WebSocket. The
/// publisher serializes a typed `ServerMessage` once and fans out the same
/// string to every subscriber on the topic, so slow consumers only cost a
/// `try_send` rather than repeated JSON encoding.
pub type OutboundFrame = String;

/// Subscriber handle stored in the registry. Holds the outbound channel of a
/// single connection plus the id used to remove it on unsubscribe/disconnect.
#[derive(Clone)]
pub struct SubscriberHandle {
    pub id: SubscriberId,
    pub sender: mpsc::Sender<OutboundFrame>,
}

/// Concurrent topic registry. One instance per process, shared via `Arc`.
pub struct Registry {
    /// Topic -> active subscribers on that topic.
    topics: DashMap<Topic, Vec<SubscriberHandle>>,
    /// Monotonic counter for `SubscriberId` allocation.
    next_id: AtomicU64,
}

impl Registry {
    /// Create an empty registry. Typically wrapped in `Arc` and cloned into
    /// app state, publish sites, and connection tasks.
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            topics: DashMap::new(),
            next_id: AtomicU64::new(1),
        })
    }

    /// Allocate a fresh `SubscriberId`. Monotonic per-process.
    pub fn next_id(&self) -> SubscriberId {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Attach a subscriber to a topic. Idempotent on `id`: if the same id is
    /// already subscribed, the existing entry stays (duplicate subscribes are
    /// a client bug, not a registry failure).
    pub fn subscribe(&self, topic: Topic, handle: SubscriberHandle) {
        let mut entry = self.topics.entry(topic).or_default();
        if !entry.iter().any(|h| h.id == handle.id) {
            entry.push(handle);
        }
    }

    /// Detach a specific subscriber from a topic. If the topic's subscriber
    /// list goes empty, the topic entry is removed from the registry.
    pub fn unsubscribe(&self, topic: &str, subscriber_id: SubscriberId) {
        let mut remove_topic = false;
        if let Some(mut entry) = self.topics.get_mut(topic) {
            entry.retain(|h| h.id != subscriber_id);
            remove_topic = entry.is_empty();
        }
        if remove_topic {
            self.topics.remove(topic);
        }
    }

    /// Detach a subscriber from every topic. Called when a connection drops
    /// so that the `Vec` it owned is emptied in one pass (rather than making
    /// the connection task track its own subscription set separately — the
    /// connection still does, but this is the authoritative cleanup).
    pub fn unsubscribe_all(&self, subscriber_id: SubscriberId) {
        let mut empty_topics: Vec<Topic> = Vec::new();
        for mut entry in self.topics.iter_mut() {
            entry.retain(|h| h.id != subscriber_id);
            if entry.is_empty() {
                empty_topics.push(entry.key().clone());
            }
        }
        for topic in empty_topics {
            self.topics.remove(&topic);
        }
    }

    /// Snapshot the current subscriber handles on a topic. Returns an owned
    /// `Vec` so the publisher can fan out without holding the dashmap shard
    /// lock during each `try_send`.
    pub fn subscribers_of(&self, topic: &str) -> Vec<SubscriberHandle> {
        self.topics
            .get(topic)
            .map(|entry| entry.clone())
            .unwrap_or_default()
    }

    /// Number of active subscribers on a topic. Mainly for diagnostics; not
    /// a guarantee — the count can change before the caller acts on it.
    pub fn subscribers_count(&self, topic: &str) -> usize {
        self.topics.get(topic).map(|e| e.len()).unwrap_or(0)
    }
}
