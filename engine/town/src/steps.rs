//! Raising a town in small steps, while somebody walks towards it.
//!
//! A large city takes longer than a frame. So whatever takes long on the way to one is an `async fn` that says
//! [`pause`] now and then, and whoever wants the town goes on with it from frame to frame. Nothing here waits for
//! anything: a step begins where the last one stopped. What comes of it is the same town, however many steps it took.

use crate::raise::{Country, Town, in_steps};
use atlas::{Layout, Refused, View};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

/// A good moment to stop for a while.
pub(crate) fn pause() -> impl Future<Output = ()> {
    let mut stopped = false;
    std::future::poll_fn(move |_| {
        if std::mem::replace(&mut stopped, true) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
}

/// Goes through all the steps at once.
pub(crate) fn at_once<T>(work: impl Future<Output = T>) -> T {
    let mut work = std::pin::pin!(work);
    loop {
        if let Some(done) = go_on(work.as_mut()) {
            return done;
        }
    }
}

fn go_on<F: Future + ?Sized>(work: Pin<&mut F>) -> Option<F::Output> {
    match work.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(done) => Some(done),
        Poll::Pending => None,
    }
}

/// A town that isn't there yet.
pub struct Rising(Pin<Box<dyn Future<Output = Result<Town, Refused>>>>);

impl std::fmt::Debug for Rising {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Rising")
    }
}

impl Rising {
    /// Begins with a town. [`crate::raise`] does all of it at once.
    pub fn new(layout: Layout, view: Option<View>, country: Arc<Country>) -> Rising {
        Rising(Box::pin(async move {
            in_steps(&layout, view.as_ref(), &country).await
        }))
    }

    /// Goes one step on, which takes about a millisecond on a computer. Gives the town when it is done, and isn't asked
    /// again after that.
    pub fn step(&mut self) -> Option<Result<Town, Refused>> {
        go_on(self.0.as_mut())
    }
}
