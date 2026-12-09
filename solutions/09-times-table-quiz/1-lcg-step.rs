//! # Exercise 1: Build a Wrapping LCG Step
//!
//! Implement two deterministic PRNG helpers using wrapping arithmetic:
//! - `next_lcg_state(state: u64) -> u64`: compute
//!   `state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407)`.
//! - `roll_die(state: u64, sides: u32) -> (u64, u32)`: advance the state with
//!   `next_lcg_state`, then map the upper bits `(updated >> 33)` into a roll
//!   from `1` through `sides` inclusive (`((updated >> 33) % (sides as u64)) as u32 + 1`,
//!   assuming `sides >= 1`), returning `(updated, roll)`.

const MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const INCREMENT: u64 = 1_442_695_040_888_963_407;

pub fn next_lcg_state(state: u64) -> u64 {
    state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT)
}

pub fn roll_die(state: u64, sides: u32) -> (u64, u32) {
    let updated = next_lcg_state(state);
    // Use the upper bits modulo `sides`, then shift into 1..=sides.
    let roll = ((updated >> 33) % (sides as u64)) as u32 + 1;
    (updated, roll)
}
