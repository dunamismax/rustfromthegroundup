//! Binary entry point for Lesson 39: Testing.
//!
//! Run it with: `cargo run -p l39-testing`
//! Run all tests with: `cargo test -p l39-testing`

use std::io;

fn main() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    l39_testing::summarize_scores(&mut reader, &mut writer)?;
    Ok(())
}
