//! # Exercise 2: Deadlock-Free Parallel Account Transfers
//!
//! Write `run_transfers(initial_balances: &[u64], transfers: &[(usize, usize, u64)]) -> Vec<u64>`:
//! - Wrap each initial balance in its own `Mutex<u64>` inside a shared `Arc<Vec<Mutex<u64>>>`.
//! - Run each `(from, to, amount)` transfer in parallel across threads (for
//!   example with `thread::scope` or chunked worker threads).
//! - Always acquire the smaller account index's lock first so opposite-direction
//!   transfers can never deadlock.
//! - Ignore self-transfers (`from == to`), out-of-bounds indices, and transfers
//!   where the source balance is smaller than `amount`.
//! - Return the final balances in account order.

use std::sync::{Arc, Mutex};
use std::thread;

fn apply_transfer(accounts: &[Mutex<u64>], from: usize, to: usize, amount: u64) {
    if from == to || from >= accounts.len() || to >= accounts.len() {
        return;
    }

    // Acquire locks strictly in ascending index order so no circular wait can form.
    let (first_idx, second_idx, from_is_first) = if from < to {
        (from, to, true)
    } else {
        (to, from, false)
    };

    let mut first = accounts[first_idx]
        .lock()
        .expect("account lock not poisoned");
    let mut second = accounts[second_idx]
        .lock()
        .expect("account lock not poisoned");

    let (src, dst) = if from_is_first {
        (&mut *first, &mut *second)
    } else {
        (&mut *second, &mut *first)
    };

    if *src >= amount {
        *src -= amount;
        *dst += amount;
    }
}

#[must_use]
pub fn run_transfers(initial_balances: &[u64], transfers: &[(usize, usize, u64)]) -> Vec<u64> {
    let accounts = Arc::new(
        initial_balances
            .iter()
            .copied()
            .map(Mutex::new)
            .collect::<Vec<_>>(),
    );

    if !transfers.is_empty() {
        let workers = 4.min(transfers.len());
        let chunk_size = transfers.len().div_ceil(workers);
        thread::scope(|scope| {
            for chunk in transfers.chunks(chunk_size) {
                let shared = Arc::clone(&accounts);
                scope.spawn(move || {
                    for &(from, to, amount) in chunk {
                        apply_transfer(&shared, from, to, amount);
                    }
                });
            }
        });
    }

    accounts
        .iter()
        .map(|m| *m.lock().expect("account lock not poisoned"))
        .collect()
}
