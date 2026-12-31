use std::future::{Future, poll_fn};
use std::pin::pin;

pub async fn nudged<T>(told: impl Future<Output = T>, nudge: impl Future) -> T {
    let mut told = pin!(told);
    let mut nudge = pin!(nudge);
    let mut is_nudged = false;
    poll_fn(|context| {
        let told = told.as_mut().poll(context);
        is_nudged = is_nudged || nudge.as_mut().poll(context).is_ready();
        told
    })
    .await
}
