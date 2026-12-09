//! # Lesson 8: Tuples and Arrays
//!
//! Part 1: First Steps. First published 2026-12-09.
//!
//! Grouping fixed numbers of values with tuples and arrays: tuple indexing and
//! destructuring, array types `[T; N]` and repeat syntax `[value; N]`,
//! zero-based `usize` indexing, runtime bounds checks and out-of-bounds
//! panics, and iterating over arrays with `for`.
//!
//! Run it with: `cargo run -p l08-tuples-and-arrays`

// --- LESSON START ---

// --- Part 1: Tuples and Destructuring ---
//
// A TUPLE groups a fixed number of values that may have DIFFERENT types,
// written inside parentheses: `("Ada", 95_u32, true)` has type `(&str, u32, bool)`.
//
// Once created, a tuple cannot grow or shrink. You can read its fields in two
// ways:
// 1. DESTRUCTURING -- unpacking every piece into named variables in one `let`:
//    `let (x, y) = point;`
// 2. Dot-indexing by zero-based position: `point.0`, `point.1`.
//
// Fun fact: an empty tuple `()` is the unit type from Lesson 4!
fn manhattan_distance(origin: (i32, i32), target: (i32, i32)) -> i32 {
    let (x1, y1) = origin;
    let (x2, y2) = target;
    (x2 - x1).abs() + (y2 - y1).abs()
}

// --- Part 2: Arrays and Iterating with `for` ---
//
// An ARRAY holds a fixed number of values that ALL HAVE THE SAME TYPE.
// Its type includes both the element type and the length: `[i32; 5]` is an
// array of exactly 5 `i32` values.
//
// You access an element with a zero-based INDEX of type `usize`:
// - `scores[0]` is the first element.
// - `scores[4]` is the fifth (and last) element of a 5-element array.
// - `scores.len()` returns the length (`5` as a `usize`).
//
// Tuples are handy for returning multiple summary values from a single
// function without defining a custom struct yet (structs arrive in Lesson 19).
fn summarize_scores(scores: [i32; 5]) -> (i32, i32, i32) {
    let mut lowest = scores[0];
    let mut highest = scores[0];
    let mut total = 0;

    // `for score in scores` visits every element in order without manual index
    // math, so it can never go out of bounds.
    for score in scores {
        if score < lowest {
            lowest = score;
        }
        if score > highest {
            highest = score;
        }
        total += score;
    }

    (lowest, highest, total)
}

// --- Part 3: Bounds Checks and Avoiding Out-of-Bounds Panics ---
//
// Every time you write `values[index]`, Rust performs a BOUNDS CHECK: if
// `index >= values.len()`, the program PANICS immediately and exits instead of
// silently reading unrelated memory.
//
// When an index comes from user input or a calculation, check `index < values.len()`
// first (or use `.get(index)`, which returns an `Option` -- taught in Lesson 22).
fn safe_lookup(values: [i32; 4], index: usize, fallback: i32) -> i32 {
    if index < values.len() {
        values[index]
    } else {
        fallback
    }
}

fn count_at_least(scores: [i32; 5], threshold: i32) -> usize {
    let mut count: usize = 0;
    for score in scores {
        if score >= threshold {
            count += 1;
        }
    }
    count
}

fn main() {
    // A tuple holding three different types: (&str, u32, bool).
    let record: (&str, u32, bool) = ("Ada", 95, true);
    let (name, score, passed) = record;
    println!("Record: {name} scored {score} (passed: {passed})");
    println!("First tuple field via .0: {}", record.0);

    // Passing tuples to a function and destructuring inside:
    let dist = manhattan_distance((2, 3), (6, 6));
    println!("Manhattan distance: {dist}");

    // An array of 5 i32 values, summarized into a 3-tuple:
    let scores: [i32; 5] = [88, 72, 98, 91, 83];
    let (min, max, sum) = summarize_scores(scores);
    println!("Scores summary -> min: {min}, max: {max}, sum: {sum}");
    println!("Scores >= 90: {}", count_at_least(scores, 90));

    // Repeat syntax `[value; count]` initializes every slot to the same value:
    let zeros: [i32; 4] = [0; 4];
    println!(
        "Zeros buffer: {} elements, all equal to {}",
        zeros.len(),
        zeros[0]
    );

    // Zero-based indexing: index 0 is the first element, `len() - 1` is the last.
    let table: [i32; 4] = [10, 20, 30, 40];
    println!("First: {}, Last: {}", table[0], table[table.len() - 1]);
    print!("All table values:");
    for value in table {
        print!(" {value}");
    }
    println!();

    // Safe lookup prevents an out-of-bounds panic when index >= table.len():
    println!("Safe lookup at 2: {}", safe_lookup(table, 2, -1));
    println!("Safe lookup at 9: {}", safe_lookup(table, 9, -1));
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - A tuple `(A, B, ...)` groups a fixed number of values of possibly different
//   types; unpack it with destructuring `let (a, b) = t;` or dot-indexing `t.0`.
// - An array `[T; N]` stores `N` values of the same type `T` with a fixed
//   length known at compile time; `[val; N]` repeats `val` `N` times.
// - Array indices are zero-based `usize` values (`0` through `arr.len() - 1`).
// - Rust checks array bounds at runtime and panics on out-of-bounds indexing
//   instead of reading invalid memory.
// - Prefer `for item in array` when you want every element; check
//   `index < array.len()` before indexing with a computed `usize`.

// Automated tests (`cargo test -p l08-tuples-and-arrays`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{count_at_least, manhattan_distance, safe_lookup, summarize_scores};

    #[test]
    fn computes_manhattan_distance_from_tuple_points() {
        assert_eq!(manhattan_distance((2, 3), (6, 6)), 7);
        assert_eq!(manhattan_distance((5, 5), (5, 5)), 0);
        assert_eq!(manhattan_distance((-2, 4), (3, -1)), 10);
    }

    #[test]
    fn summarizes_array_scores_into_tuple() {
        let scores = [88, 72, 98, 91, 83];
        assert_eq!(summarize_scores(scores), (72, 98, 432));
        assert_eq!(summarize_scores([-5, -1, -9, -3, -2]), (-9, -1, -20));
    }

    #[test]
    fn counts_scores_meeting_threshold() {
        let scores = [88, 72, 98, 91, 83];
        assert_eq!(count_at_least(scores, 90), 2);
        assert_eq!(count_at_least(scores, 100), 0);
        assert_eq!(count_at_least(scores, 70), 5);
    }

    #[test]
    fn safe_lookup_returns_element_or_fallback() {
        let table = [10, 20, 30, 40];
        assert_eq!(safe_lookup(table, 0, -1), 10);
        assert_eq!(safe_lookup(table, 3, -1), 40);
        assert_eq!(safe_lookup(table, 4, -1), -1);
        assert_eq!(safe_lookup(table, 99, -1), -1);
    }
}
