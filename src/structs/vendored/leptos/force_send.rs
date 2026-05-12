use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct ForceSend<F>(pub F);

#[cfg(target_arch = "wasm32")]
unsafe impl<F> Send for ForceSend<F> {}

impl<F: Future> Future for ForceSend<F> {
    type Output = F::Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        unsafe { self.map_unchecked_mut(|s| &mut s.0) }.poll(cx)
    }
}

pub fn force_send<F: Future>(f: F) -> ForceSend<F> {
    ForceSend(f)
}
