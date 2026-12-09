use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn main() {
    let word = String::from("async");
    let mut fut = pin!(async move { word.len() });
    let mut cx = Context::from_waker(Waker::noop());
    if let Poll::Ready(n) = fut.as_mut().poll(&mut cx) {
        println!("len = {n}");
    }
}
