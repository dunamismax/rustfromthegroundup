use std::future::Future;
use std::pin::pin;
use std::task::{Context, Waker};

fn main() {
    let mut fut = pin!(async { 6 * 7 });
    let mut cx = Context::from_waker(Waker::noop());
    println!("{:?}", fut.as_mut().poll(&mut cx));
}
