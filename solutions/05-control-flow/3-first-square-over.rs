//! # Exercise 3: Returning a Value from `loop`
//!
//! Use a `loop` expression that returns via `break` the smallest positive
//! integer `n` (`u32`, starting at `1`) whose square `n * n` is strictly
//! greater than `target`.

pub fn first_square_root_over(target: u32) -> u32 {
    let mut n: u32 = 1;
    // `break n;` exits the loop and produces `n` as the function's return value.
    loop {
        if n * n > target {
            break n;
        }
        n += 1;
    }
}
