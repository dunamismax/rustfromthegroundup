//! # Lesson 13: Mutable References
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! Editing borrowed data in place with mutable references (`&mut T`),
//! dereferencing with `*`, Rust's "many readers OR one writer" rule enforced by
//! the borrow checker (`E0499` and `E0502`), and how the compiler tracks when a
//! borrow ends at its last use.
//!
//! Run it with: `cargo run -p l13-mutable-references`

// --- LESSON START ---

// --- Part 1: Borrowing With Permission to Mutate (`&mut T`) ---
//
// In Lesson 12, `&T` created a shared, read-only reference. When a function
// needs to modify the caller's value in place without taking ownership, it
// accepts a MUTABLE REFERENCE written `&mut T`.
//
// Two things are required to create a mutable reference:
//   1. The owning variable must be declared `mut` (`let mut msg = ...`).
//   2. Both the call site and the parameter write `&mut` (`append_exclaim(&mut msg)`).
//
//   BEFORE calling `append_exclaim(&mut msg)`:
//   STACK (main frame)                     HEAP
//   +--------------------+                 +---+---+---+---+---+
//   | mut msg: String    |                 | H | e | l | l | o |
//   |   ptr  ------------+---------------->|   |   |   |   |   |
//   |   len = 5, cap = 5 |                 +---+---+---+---+---+
//   +--------------------+
//
//   DURING `append_exclaim(text: &mut String)` (sole writer; may reallocate!):
//   STACK                                  HEAP (resized in place)
//   +--------------------+
//   | append_exclaim()   |
//   |   text: &mut -----+--+
//   +--------------------+ |
//   | main() frame       | v               +---+---+---+---+---+---+
//   |   mut msg: String <-+                | H | e | l | l | o | ! |
//   |     ptr -----------+---------------->|   |   |   |   |   |   |
//   |     len=6, cap>=6  |                 +---+---+---+---+---+---+
//   +--------------------+
//
//   AFTER `append_exclaim` returns:
//   `msg` is still owned by `main`, and its bytes now end with '!'.
fn append_exclaim(text: &mut String) {
    text.push('!');
}

// --- Part 2: Dereferencing (`*`) to Update Values ---
//
// Method calls like `text.push('!')` follow the reference automatically.
// To assign to a primitive value behind `&mut i32`, use `*` to DEREFERENCE
// the reference -- meaning "follow the reference to the value it points to."
fn add_bonus(score: &mut i32, bonus: i32) {
    *score += bonus;
}

// The same dereference `*` lets a function update every element of a borrowed
// fixed-size array in place without copying the whole array back and forth.
fn clamp_scores(scores: &mut [i32; 5], max_score: i32) {
    for score in scores {
        if *score > max_score {
            *score = max_score;
        }
    }
}

// --- Part 3: The Borrow Rule ("Many Readers OR One Writer") ---
//
// Rust's BORROW CHECKER enforces one core rule on every value at any point in
// time. You may have EITHER:
//   - any number of shared references (`&T`) -- "many readers", OR
//   - exactly ONE mutable reference (`&mut T`) -- "one writer",
//   but NEVER both at the same time, and NEVER two active `&mut T` at once.
//
// Why? Look back at the heap diagram above! When `push_str` grows a `String`
// past its capacity, it allocates a NEW heap buffer and frees the OLD one:
//
//   DANGEROUS (FORBIDDEN by the borrow checker):
//   +-------------------+
//   | reader: &String --+----> old heap buffer [FREED! dangling pointer!]
//   +-------------------+
//   | writer: &mut -----+----> updates `msg` to point at NEW heap buffer
//   +-------------------+
//
// Allowing a reader alongside a writer (error `E0502`), or two writers at once
// (error `E0499`), could leave one reference pointing at freed memory or cause
// two writers to step on each other's changes.
//
// --- Part 4: When Does a Borrow End? ---
//
// A borrow does NOT last all the way to the closing `}` of the block. The
// borrow checker tracks the LAST USE of each reference. Once every active
// reader has been used for the last time, those shared borrows end and you can
// immediately take a `&mut` borrow in the very same scope!
//
//   TIMELINE inside `main`:
//     let r1 = &status;                  <-- shared borrow starts
//     let r2 = &status;                  <-- second shared borrow starts
//     println!("{r1} / {r2}");           <-- last use of `r1` and `r2` (ALL readers done!)
//     let writer = &mut status;          <-- safe! zero readers remain
//     append_status_tag(writer, "go");   <-- sole writer mutates `status`
fn append_status_tag(status: &mut String, tag: &str) {
    status.push_str(" [");
    status.push_str(tag);
    status.push(']');
}

fn main() {
    let mut message = String::from("Hello, Rust");
    append_exclaim(&mut message);
    println!("After append_exclaim: {message}");

    let mut score = 20;
    add_bonus(&mut score, 5);
    println!("After add_bonus: score = {score}");

    let mut scores = [10, 120, 75, 105, 40];
    clamp_scores(&mut scores, 100);
    println!(
        "Clamped scores: [{}, {}, {}, {}, {}]",
        scores[0], scores[1], scores[2], scores[3], scores[4]
    );

    // Sequential borrows in one scope: readers first, then one writer.
    let mut status = String::from("Ready");
    let r1 = &status;
    let r2 = &status;
    println!("Readers saw '{r1}' ({} bytes) and '{r2}'", r1.len());
    // Neither `r1` nor `r2` is used after the line above, so both shared borrows end!

    let writer = &mut status;
    append_status_tag(writer, "go");
    println!("Writer updated status to '{status}'");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - A mutable reference (`&mut T`) lets a function or variable modify a value
//   in place without taking ownership; the owner must be `mut`.
// - Use `*` to dereference a mutable reference when assigning to the underlying
//   value (such as `*score += bonus`).
// - At any instant, the borrow checker allows either any number of shared
//   references (`&T`) OR one mutable reference (`&mut T`), never both (`E0502`)
//   and never two mutable references at once (`E0499`).
// - A borrow ends at the reference's last use, not at the end of its enclosing
//   block, so readers and writers can take turns in the same scope.

// Automated tests (`cargo test -p l13-mutable-references`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{add_bonus, append_exclaim, append_status_tag, clamp_scores};

    #[test]
    fn mutates_string_in_place_via_mut_ref() {
        let mut msg = String::from("Hello");
        append_exclaim(&mut msg);
        assert_eq!(msg, "Hello!");
    }

    #[test]
    fn updates_integer_and_array_through_mut_refs() {
        let mut score = 15;
        add_bonus(&mut score, 10);
        assert_eq!(score, 25);

        let mut scores = [5, 100, 150, 99, 200];
        clamp_scores(&mut scores, 100);
        assert_eq!(scores, [5, 100, 100, 99, 100]);
    }

    #[test]
    fn allows_mutable_borrow_after_shared_borrows_end() {
        let mut status = String::from("Ready");
        let r1 = &status;
        let r2 = &status;
        assert_eq!(r1.len(), 5);
        assert_eq!(r2, "Ready");

        append_status_tag(&mut status, "go");
        assert_eq!(status, "Ready [go]");
    }
}
