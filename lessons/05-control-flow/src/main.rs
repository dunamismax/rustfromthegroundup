//! # Lesson 5: Control Flow
//!
//! Part 1: First Steps. First published 2026-12-06.
//!
//! Making decisions and repeating work in Rust: `if` / `else` as an expression,
//! `loop` returning a value via `break`, `while` loops, `for` loops over
//! inclusive and exclusive ranges, and labelled breaks across nested loops.
//!
//! Run it with: `cargo run -p l05-control-flow`

// --- LESSON START ---

// --- Part 1: `if` as an Expression ---
//
// An `if` checks a CONDITION, which MUST be a `bool` (Rust never treats `0` or
// `1` as false or true). Unlike C, you do not wrap the condition in parentheses.
//
// Because `if` is an expression, every BRANCH (`if`, `else if`, `else`) can
// produce a value of the same type, so you can return it directly or bind it
// with `let`.
fn classify_temperature(celsius: i32) -> &'static str {
    if celsius <= 0 {
        "freezing"
    } else if celsius < 20 {
        "cool"
    } else {
        "warm"
    }
}

// --- Part 2: `loop` Returning a Value ---
//
// `loop` starts a LOOP that repeats forever until you stop it with `break`.
// Because `loop` is also an expression, you can attach a value to `break`
// (`break value;`), and that value becomes the result of the `loop` expression.
fn first_power_of_two_at_least(target: u32) -> u32 {
    let mut power = 1;
    loop {
        if power >= target {
            break power;
        }
        power *= 2;
    }
}

// --- Part 3: `while` Loops ---
//
// A `while` loop repeats its body as long as its condition stays `true`.
fn count_halvings(start: u32) -> u32 {
    let mut value = start;
    let mut steps = 0;
    while value > 1 {
        value /= 2;
        steps += 1;
    }
    steps
}

// --- Part 4: `for` Loops Over Ranges and `continue` ---
//
// A RANGE represents a sequence of consecutive integers:
// - `1..10` is exclusive of the end (`1, 2, ..., 9`);
// - `1..=10` is inclusive of the end (`1, 2, ..., 10`).
//
// `continue` skips the rest of the current iteration and moves straight to the
// next number in the range.
fn sum_evens_up_to(limit: u32) -> u32 {
    let mut total = 0;
    for n in 1..=limit {
        if n % 2 != 0 {
            continue;
        }
        total += n;
    }
    total
}

// --- Part 5: Labelled Breaks ---
//
// When one loop sits inside another, a plain `break` exits only the innermost
// loop. Attaching a LOOP LABEL (starting with a single quote, like `'outer:`)
// lets `break 'outer;` exit both loops at once.
fn first_grid_product_at_least(limit: i32) -> i32 {
    let mut found = 0;
    'outer: for row in 1..=10 {
        for col in 1..=10 {
            let product = row * col;
            if product >= limit {
                found = product;
                break 'outer;
            }
        }
    }
    found
}

fn main() {
    let feel = classify_temperature(12);
    println!("12 C feels {feel}");

    let power = first_power_of_two_at_least(50);
    println!("First power of two >= 50: {power}");

    let steps = count_halvings(16);
    println!("Halvings from 16 down to 1: {steps}");

    let evens = sum_evens_up_to(10);
    println!("Sum of even numbers in 1..=10: {evens}");

    let product = first_grid_product_at_least(35);
    println!("First grid product >= 35 (in 1..=10 x 1..=10): {product}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `if` conditions must be `bool`, with no surrounding parentheses, and every
//   branch of a value-producing `if` expression must return the same type.
// - `loop` repeats until `break`; `break value;` hands a value out of `loop`.
// - `while` loops while a condition is `true`.
// - `for n in a..b` excludes `b`; `for n in a..=b` includes `b`. `continue`
//   skips to the next iteration.
// - Prefix an outer loop with `'label:` so `break 'label;` or
//   `continue 'label;` can exit or advance the outer loop directly.

// Automated tests (`cargo test -p l05-control-flow`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{
        classify_temperature, count_halvings, first_grid_product_at_least,
        first_power_of_two_at_least, sum_evens_up_to,
    };

    #[test]
    fn classifies_all_temperature_bands() {
        assert_eq!(classify_temperature(-5), "freezing");
        assert_eq!(classify_temperature(0), "freezing");
        assert_eq!(classify_temperature(12), "cool");
        assert_eq!(classify_temperature(20), "warm");
    }

    #[test]
    fn loop_returns_smallest_power_of_two() {
        assert_eq!(first_power_of_two_at_least(1), 1);
        assert_eq!(first_power_of_two_at_least(50), 64);
        assert_eq!(first_power_of_two_at_least(64), 64);
    }

    #[test]
    fn while_counts_halvings_down_to_one() {
        assert_eq!(count_halvings(1), 0);
        assert_eq!(count_halvings(16), 4);
        assert_eq!(count_halvings(15), 3);
    }

    #[test]
    fn for_sums_evens_inclusively() {
        assert_eq!(sum_evens_up_to(0), 0);
        assert_eq!(sum_evens_up_to(10), 30);
    }

    #[test]
    fn labelled_break_stops_at_first_matching_grid_product() {
        assert_eq!(first_grid_product_at_least(35), 36);
        assert_eq!(first_grid_product_at_least(1), 1);
        assert_eq!(first_grid_product_at_least(500), 0);
    }
}
