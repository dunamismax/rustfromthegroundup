//! # Lesson 2: Variables and Mutability
//!
//! Part 1: First Steps. First published 2026-12-06.
//!
//! How Rust binds names to values with `let`, why variables are immutable by
//! default, how `mut` opts into change, how shadowing creates a fresh binding,
//! and when to use `const`.
//!
//! Run it with: `cargo run -p l02-variables-and-mutability`

// --- LESSON START ---

// A CONSTANT is a named value fixed at compile time. Unlike `let`, a `const`:
// - can be declared outside any function (like right here at the top of the file);
// - MUST write its type explicitly (`: i32`, a whole number -- Lesson 3 covers
//   every numeric type in detail);
// - can NEVER be marked `mut`;
// - uses `SCREAMING_SNAKE_CASE` by Rust convention.
const STARTING_LIVES: i32 = 3;
const ROUND_BONUS: i32 = 50;

// --- Part 1: Immutable by Default, Mutable with `mut` ---
//
// `let` creates a VARIABLE: a name bound to a value.
//
// In Rust, every variable is IMMUTABLE by default -- once bound, you cannot
// assign a new value to it. That design prevents accidental edits when reading
// a long program: if a binding has no `mut`, you know its value never changes.
//
// When a value genuinely needs to change over time, opt in with `mut` to make
// it MUTABLE.
fn score_after_two_rounds() -> i32 {
    // Immutable: `round_one` never changes after this line.
    let round_one = 10;

    // Mutable: `score` starts at `round_one` and grows when round two ends.
    let mut score = round_one;

    // `+=` updates `score` in place (adding 25 to its current value).
    score += 25;

    score
}

// --- Part 2: Shadowing and Scope ---
//
// SHADOWING means declaring a brand-new variable with `let` using the same
// name as an earlier one. The new binding hides ("shadows") the old one until
// the current SCOPE (the enclosing `{ ... }` block) ends.
//
// Notice that `steps` below is never `mut`: each `let steps = ...;` creates a
// fresh immutable variable.
fn shadowed_outer_steps() -> i32 {
    let steps = 5;
    let steps = steps + 3;

    // Curly braces `{ ... }` start a smaller inner SCOPE.
    {
        // This `steps` exists only inside these braces and shadows the outer
        // `steps` (8), giving 16 here.
        let steps = steps * 2;
        println!("Inner scope steps: {steps}");
    }
    // When the inner block ends, its `steps` disappears and the outer `steps`
    // (still 8) comes back into view.
    steps
}

// Shadowing can even change a variable's type, which `mut` does not allow.
// First `amount` holds text (`"five"`), then we shadow it with the number `5`.
fn shadow_type_change() -> i32 {
    let amount = "five";
    println!("Before shadowing, amount is text: {amount}");

    let amount = 5;
    println!("After shadowing, amount is a number: {amount}");
    amount
}

// Combining an immutable binding with a compile-time constant.
fn score_with_bonus() -> i32 {
    let base = score_after_two_rounds();
    base + ROUND_BONUS
}

fn main() {
    // Putting a variable name directly inside `{...}` in `println!` prints its
    // value cleanly.
    println!("Starting lives: {STARTING_LIVES}");

    let score = score_after_two_rounds();
    println!("Score after two rounds: {score}");

    let outer_steps = shadowed_outer_steps();
    println!("Outer scope steps: {outer_steps}");

    let _count = shadow_type_change();

    let total = score_with_bonus();
    println!("Total with bonus: {total}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `let` creates an immutable variable by default; trying to reassign it
//   without `mut` fails to compile with `E0384`.
// - `let mut` makes a variable mutable so you can update its value in place.
// - Shadowing (`let x = ...;` again) creates a new variable with the same name
//   that can stay immutable and can even have a different type.
// - A variable lives only inside its enclosing `{ ... }` scope; inner shadowing
//   never changes an outer variable.
// - `const` defines a compile-time constant with an explicit type and
//   `SCREAMING_SNAKE_CASE` name.

// Automated tests (`cargo test -p l02-variables-and-mutability`).
// `#[test]` marks each test function; `assert_eq!` checks both sides match.
#[cfg(test)]
mod tests {
    use super::{
        STARTING_LIVES, score_after_two_rounds, score_with_bonus, shadow_type_change,
        shadowed_outer_steps,
    };

    #[test]
    fn starting_lives_is_three() {
        assert_eq!(STARTING_LIVES, 3);
    }

    #[test]
    fn mutable_score_accumulates_both_rounds() {
        assert_eq!(score_after_two_rounds(), 35);
    }

    #[test]
    fn inner_shadowing_leaves_outer_binding_unchanged() {
        assert_eq!(shadowed_outer_steps(), 8);
    }

    #[test]
    fn shadowing_allows_changing_type() {
        assert_eq!(shadow_type_change(), 5);
    }

    #[test]
    fn bonus_adds_constant_to_score() {
        assert_eq!(score_with_bonus(), 85);
    }
}
