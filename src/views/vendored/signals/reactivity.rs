use std::future::Future;

use leptos::prelude::*;

use crate::meltdown::MeltDown;
use crate::structs::vendored::leptos::{LiveResource, PolledResource, ReactiveSignal};

pub fn use_resource_effect<T, F, Fut>(loader: F) -> ReactiveSignal<T>
where
    T: 'static + Send + Sync,
    F: Fn() -> Fut + 'static + Clone,
    Fut: Future<Output = Result<T, MeltDown>> + 'static,
{
    let signal: ReactiveSignal<T> = RwSignal::new(None);
    #[cfg(target_arch = "wasm32")]
    {
        Effect::new(move |_| {
            let loader = loader.clone();
            leptos::task::spawn_local(async move {
                let result = loader().await;
                signal.set(Some(result));
            });
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _loader: F = loader;
    }
    signal
}

pub fn use_polled_resource<T, F, Fut>(loader: F, interval_ms: u32) -> PolledResource<T>
where
    T: 'static + Send + Sync,
    F: Fn() -> Fut + 'static + Clone,
    Fut: Future<Output = Result<T, MeltDown>> + 'static,
{
    let signal: ReactiveSignal<T> = RwSignal::new(None);
    let refetch_trigger: RwSignal<u32> = RwSignal::new(0);

    #[cfg(target_arch = "wasm32")]
    {
        polled::wire(loader, signal, refetch_trigger, interval_ms);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _loader: F = loader;
        let _interval_ms: u32 = interval_ms;
    }

    PolledResource { signal, refetch_trigger }
}

pub fn use_live_resource<T, F, Fut>(loader: F, topic: impl Into<String>) -> LiveResource<T>
where
    T: 'static + Send + Sync,
    F: Fn() -> Fut + 'static + Clone,
    Fut: Future<Output = Result<T, MeltDown>> + 'static,
{
    let signal: ReactiveSignal<T> = RwSignal::new(None);
    let topic_str: String = topic.into();

    #[cfg(target_arch = "wasm32")]
    {
        live::wire(loader, signal, topic_str);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _loader: F = loader;
        let _topic: String = topic_str;
    }

    LiveResource { signal }
}

pub fn use_topic_refetch(topic: impl Into<String>, refetch: RwSignal<u32>) {
    let topic_str: String = topic.into();
    #[cfg(target_arch = "wasm32")]
    {
        live::wire_refetch(topic_str, refetch);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _topic: String = topic_str;
        let _refetch: RwSignal<u32> = refetch;
    }
}

pub fn use_topic_stream<F>(topic: impl Into<String>, on_event: F)
where
    F: Fn(&serde_json::Value) + 'static + Clone,
{
    let topic_str: String = topic.into();
    #[cfg(target_arch = "wasm32")]
    {
        live::wire_stream(topic_str, on_event);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _topic: String = topic_str;
        let _on_event: F = on_event;
    }
}

#[cfg(target_arch = "wasm32")]
mod polled {
    use std::cell::RefCell;
    use std::future::Future;
    use std::rc::Rc;

    use gloo_timers::callback::Interval;
    use leptos::prelude::*;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use web_sys::VisibilityState;

    use crate::meltdown::{MeltDown, MeltType};
    use crate::structs::vendored::leptos::{PolledState, ReactiveSignal, WasmDrop};

    pub(super) fn wire<T, F, Fut>(loader: F, signal: ReactiveSignal<T>, refetch_trigger: RwSignal<u32>, interval_ms: u32)
    where
        T: 'static + Send + Sync,
        F: Fn() -> Fut + 'static + Clone,
        Fut: Future<Output = Result<T, MeltDown>> + 'static,
    {
        Effect::new({
            let loader = loader.clone();
            move |_| {
                refetch_trigger.get();
                let loader = loader.clone();
                leptos::task::spawn_local(async move {
                    let result = loader().await;
                    signal.set(Some(result));
                });
            }
        });

        let state: Rc<RefCell<PolledState>> = Rc::new(RefCell::new(PolledState::default()));

        let kick = {
            let loader = loader.clone();
            move || {
                let loader = loader.clone();
                leptos::task::spawn_local(async move {
                    let result = loader().await;
                    signal.set(Some(result));
                });
            }
        };

        if !document_hidden() {
            start_interval(&state, interval_ms, kick.clone());
        }

        match web_sys::window() {
            Some(window) => match window.document() {
                Some(document) => {
                    let state_for_cb = Rc::clone(&state);
                    let kick_for_cb = kick.clone();
                    let listener = Closure::<dyn FnMut()>::new(move || {
                        if document_hidden() {
                            state_for_cb.borrow_mut().interval = None;
                        } else if state_for_cb.borrow().interval.is_none() {
                            start_interval(&state_for_cb, interval_ms, kick_for_cb.clone());
                        }
                    });
                    let _attach: Result<(), wasm_bindgen::JsValue> = document.add_event_listener_with_callback("visibilitychange", listener.as_ref().unchecked_ref());
                    state.borrow_mut().visibility_listener = Some(listener);
                }
                None => (),
            },
            None => (),
        }

        let drop_box: WasmDrop<Rc<RefCell<PolledState>>> = WasmDrop::new(state);
        on_cleanup(move || {
            drop_box.consume();
        });
    }

    fn start_interval(state: &Rc<RefCell<PolledState>>, interval_ms: u32, kick: impl Fn() + 'static + Clone) {
        let interval = Interval::new(interval_ms, move || kick());
        state.borrow_mut().interval = Some(interval);
    }

    fn document_hidden() -> bool {
        let Some(window) = web_sys::window() else {
            return false;
        };
        let Some(document) = window.document() else {
            return false;
        };
        matches!(document.visibility_state(), VisibilityState::Hidden)
    }
}

#[cfg(target_arch = "wasm32")]
mod live {
    use std::cell::Cell;
    use std::future::Future;
    use std::rc::Rc;

    use futures_util::stream::StreamExt;
    use futures_util::SinkExt;
    use gloo_net::websocket::futures::WebSocket;
    use gloo_net::websocket::Message;
    use gloo_timers::future::TimeoutFuture;
    use leptos::prelude::*;

    use crate::meltdown::{MeltDown, MeltType};
    use crate::structs::vendored::leptos::{ReactiveSignal, WasmCleanup};

    fn backoff_initial_ms() -> u32 {
        crate::cfg().ws.backoff_initial_ms
    }
    fn backoff_cap_ms() -> u32 {
        crate::cfg().ws.backoff_cap_ms
    }

    pub(super) fn wire<T, F, Fut>(loader: F, signal: ReactiveSignal<T>, topic: String)
    where
        T: 'static + Send + Sync,
        F: Fn() -> Fut + 'static + Clone,
        Fut: Future<Output = Result<T, MeltDown>> + 'static,
    {
        {
            let loader = loader.clone();
            leptos::task::spawn_local(async move {
                let result = loader().await;
                signal.set(Some(result));
            });
        }

        let on_frame = move |_payload: &str| {
            let loader = loader.clone();
            leptos::task::spawn_local(async move {
                let result = loader().await;
                signal.set(Some(result));
            });
        };
        run_subscription(topic, on_frame);
    }

    pub(super) fn wire_refetch(topic: String, refetch: RwSignal<u32>) {
        let on_frame = move |_payload: &str| {
            refetch.update(|n| *n = n.wrapping_add(1));
        };
        run_subscription(topic, on_frame);
    }

    pub(super) fn wire_stream<F>(topic: String, on_event: F)
    where
        F: Fn(&serde_json::Value) + 'static + Clone,
    {
        let on_frame = move |payload: &str| {
            let Ok(parsed) = serde_json::from_str::<serde_json::Value>(payload) else {
                return;
            };
            let event = match parsed.get("event") {
                Some(v) => v,
                None => return,
            };
            on_event(event);
        };
        run_subscription(topic, on_frame);
    }

    fn run_subscription<F>(topic: String, on_frame: F)
    where
        F: Fn(&str) + 'static + Clone,
    {
        if !crate::cfg().features.ws {
            return;
        }
        let cancelled: Rc<Cell<bool>> = Rc::new(Cell::new(false));

        leptos::task::spawn_local({
            let cancelled = Rc::clone(&cancelled);
            let topic = topic.clone();
            async move {
                let mut backoff_ms = backoff_initial_ms();
                while !cancelled.get() {
                    let result = connect_and_pump(&topic, on_frame.clone(), Rc::clone(&cancelled)).await;
                    let Ok(()) = result else {
                        TimeoutFuture::new(backoff_ms).await;
                        backoff_ms = (backoff_ms.saturating_mul(2)).min(backoff_cap_ms());
                        continue;
                    };
                    if cancelled.get() {
                        break;
                    }
                    backoff_ms = backoff_initial_ms();
                }
            }
        });

        let cancelled_for_cleanup = Rc::clone(&cancelled);
        let drop_box: WasmCleanup = WasmCleanup::new(Box::new(move || cancelled_for_cleanup.set(true)));
        on_cleanup(move || drop_box.consume());
    }

    async fn connect_and_pump<F>(topic: &str, on_frame: F, cancelled: Rc<Cell<bool>>) -> Result<(), MeltDown>
    where
        F: Fn(&str) + 'static + Clone,
    {
        let url = ws_url();
        let mut ws = match WebSocket::open(&url) {
            Ok(socket) => socket,
            Err(err) => return Err(MeltDown::new(MeltType::Unexpected("ws_open".to_string()), format!("WebSocket::open({}) failed: {:?}", url, err))),
        };

        let subscribe = serde_json::json!({"op": "subscribe", "topic": topic}).to_string();
        match ws.send(Message::Text(subscribe)).await {
            Ok(()) => (),
            Err(err) => return Err(MeltDown::new(MeltType::Unexpected("ws_subscribe".to_string()), format!("subscribe send failed: {}", err))),
        }

        loop {
            let frame = match ws.next().await {
                Some(f) => f,
                None => return Ok(()),
            };
            if cancelled.get() {
                let close_result = ws.close(None, None);
                drop(close_result);
                return Ok(());
            }
            match frame {
                Ok(Message::Text(t)) => on_frame(&t),
                Ok(Message::Bytes(_b)) => on_frame(""),
                Err(err) => {
                    return Err(MeltDown::new(MeltType::Unexpected("ws_frame".to_string()), format!("ws frame error: {}", err)));
                }
            }
        }
    }

    fn ws_url() -> String {
        let Some(window) = web_sys::window() else {
            return "/ws".to_string();
        };
        let location = window.location();
        let Ok(host) = location.host() else {
            return "/ws".to_string();
        };
        let Ok(proto) = location.protocol() else {
            return "/ws".to_string();
        };
        let scheme = if proto == "https:" { "wss" } else { "ws" };
        if host.is_empty() {
            "/ws".to_string()
        } else {
            format!("{}://{}/ws", scheme, host)
        }
    }
}
