//! # Exercise 1: Spawn and Join Async Tasks
//!
//! Write `pub async fn sum_squares_tasks(inputs: Vec<i64>) -> i64`:
//! - Spawn one `tokio::spawn` task per element `x` in `inputs` that computes
//!   `x * x`.
//! - Collect all `JoinHandle`s first so tasks run concurrently, then `.await`
//!   every handle and return the total sum (returning `0` for empty input).

pub async fn sum_squares_tasks(inputs: Vec<i64>) -> i64 {
    let _ = inputs;
    todo!()
}
