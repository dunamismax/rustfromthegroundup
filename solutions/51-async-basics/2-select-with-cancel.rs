//! # Exercise 2: Cancellable Receiver Loop with `tokio::select!`
//!
//! Write `pub async fn collect_until_cancel(mut rx: tokio::sync::mpsc::Receiver<String>, mut cancel: tokio::sync::oneshot::Receiver<()>) -> Vec<String>`:
//! - Loop using `tokio::select!` (`biased;` with `&mut cancel` checked first)
//!   to collect items from `rx.recv()` into a `Vec<String>`.
//! - Stop immediately and return everything collected so far when `cancel`
//!   resolves (whether `Ok(())` or `Err(_)`) OR when `rx.recv()` returns `None`.

use tokio::sync::{mpsc, oneshot};

pub async fn collect_until_cancel(
    mut rx: mpsc::Receiver<String>,
    mut cancel: oneshot::Receiver<()>,
) -> Vec<String> {
    let mut collected = Vec::new();
    loop {
        // `biased;` polls the cancel branch first so a ready cancellation
        // signal stops the loop immediately instead of draining more messages.
        tokio::select! {
            biased;
            _ = &mut cancel => break,
            maybe_item = rx.recv() => {
                match maybe_item {
                    Some(item) => collected.push(item),
                    None => break,
                }
            }
        }
    }
    collected
}
