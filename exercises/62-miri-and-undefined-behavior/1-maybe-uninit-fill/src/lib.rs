//! # Exercise 1: Sound Initialization with `MaybeUninit`
//!
//! Implement `init_arithmetic_seq<const N: usize>(start: i32, step: i32) -> [i32; N]`
//! using `[MaybeUninit<i32>; N]`: write `start + (idx as i32) * step` into
//! every slot `0..N`, then convert the fully initialized slots into `[i32; N]`
//! using `assume_init()` with a `// SAFETY:` comment.

#[must_use]
pub fn init_arithmetic_seq<const N: usize>(_start: i32, _step: i32) -> [i32; N] {
    todo!("initialize every MaybeUninit<i32> slot before calling assume_init")
}
