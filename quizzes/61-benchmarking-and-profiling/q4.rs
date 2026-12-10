use std::time::{Duration, Instant};

fn main() {
    let start = Instant::now();
    let elapsed = start.elapsed();
    println!("elapsed_non_negative = {}", elapsed >= Duration::ZERO);
}
