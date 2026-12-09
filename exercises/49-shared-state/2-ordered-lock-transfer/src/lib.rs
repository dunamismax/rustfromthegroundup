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

#[must_use]
pub fn run_transfers(initial_balances: &[u64], transfers: &[(usize, usize, u64)]) -> Vec<u64> {
    let _ = (initial_balances, transfers);
    todo!()
}
