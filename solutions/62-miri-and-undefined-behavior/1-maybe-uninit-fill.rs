//! # Exercise 1: Sound Initialization with `MaybeUninit`
//!
//! Implement `init_arithmetic_seq<const N: usize>(start: i32, step: i32) -> [i32; N]`
//! using `[MaybeUninit<i32>; N]`: write `start + (idx as i32) * step` into
//! every slot `0..N`, then convert the fully initialized slots into `[i32; N]`
//! using `assume_init()` with a `// SAFETY:` comment.

use std::mem::MaybeUninit;

#[must_use]
pub fn init_arithmetic_seq<const N: usize>(start: i32, step: i32) -> [i32; N] {
    let mut slots: [MaybeUninit<i32>; N] = [const { MaybeUninit::uninit() }; N];

    for (idx, slot) in slots.iter_mut().enumerate() {
        let offset = i32::try_from(idx).expect("sequence length fits in i32");
        slot.write(start + offset * step);
    }

    // SAFETY: The loop above wrote a valid `i32` into every index `0..N`, so
    // every `MaybeUninit<i32>` element is fully initialized.
    slots.map(|slot| unsafe { slot.assume_init() })
}
