//! # Lesson 4: Functions and Expressions
//!
//! Part 1: First Steps. First published 2026-12-06.
//!
//! How Rust functions declare parameters and return types, the difference
//! between statements and expressions, how `{ ... }` blocks produce values,
//! and why a stray trailing semicolon changes what a function returns.
//!
//! Run it with: `cargo run -p l04-functions-and-expressions`

// --- LESSON START ---

// --- Part 1: Parameters, Arguments, and Return Types ---
//
// A function lists its inputs as PARAMETERS inside `(...)`, and every
// parameter MUST include its type annotation (Rust does not infer parameter
// types). The RETURN TYPE follows `->`.
//
// When you call `area(6, 4)`, the concrete values `6` and `4` are ARGUMENTS.
fn area(width: i32, height: i32) -> i32 {
    // An EXPRESSION evaluates to a value. `width * height` has no semicolon,
    // so it is the final expression of this function and becomes its return
    // value automatically.
    width * height
}

fn perimeter(width: i32, height: i32) -> i32 {
    2 * (width + height)
}

// Functions that only perform an action omit `-> ...`. Under the hood, they
// return the UNIT TYPE `()`, which means "no meaningful value".
fn print_room_summary(width: i32, height: i32) {
    let a = area(width, height);
    let p = perimeter(width, height);
    println!("{width} x {height} room -> area: {a}, perimeter: {p}");
}

// --- Part 2: Statements vs. Expressions, and Blocks as Values ---
//
// Rust is an expression-oriented language:
// - A STATEMENT performs an action and does NOT produce a value (`let x = 5;`,
//   or an expression with a `;` at the end, which evaluates to `()`).
// - An EXPRESSION evaluates to a value (`5 + 2`, `area(6, 4)`, or a BLOCK).
//
// A BLOCK `{ ... }` is itself an expression! Its value is the final expression
// inside the braces -- as long as you leave off the trailing semicolon.
fn order_total_cents(item_cents: i32, quantity: i32, shipping_cents: i32) -> i32 {
    let subtotal = {
        let raw = item_cents * quantity;
        // No semicolon here: the block evaluates to `raw - 100` (a 100c promo
        // discount), binding the result to `subtotal` while keeping `raw`
        // private to the block's scope.
        raw - 100
    };

    // Adding a semicolon here (`subtotal + shipping_cents;`) would turn this
    // line into a statement returning `()` instead of `i32`, causing error E0308!
    subtotal + shipping_cents
}

// --- Part 3: Composing Small Functions ---
//
// Because every function call is an expression, you can pass one function's
// result straight into another.
fn double(n: i32) -> i32 {
    n * 2
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn double_then_add_one(n: i32) -> i32 {
    add(double(n), 1)
}

fn main() {
    print_room_summary(6, 4);

    let total = order_total_cents(300, 3, 150);
    println!("Order total (with 150c shipping): {total}c");

    let stepped = double_then_add_one(7);
    println!("Double then add one to 7: {stepped}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Every function parameter needs an explicit type (`width: i32`), and the
//   return type follows `->`. Passing the wrong number of arguments fails with
//   `E0061`.
// - Functions without `->` return the unit type `()`.
// - Expressions produce values; statements perform actions (ending in `;`).
// - A `{ ... }` block is an expression whose value is its final expression
//   without a semicolon.
// - Putting a stray `;` after the final expression in a function turns it into
//   a `()` statement and triggers `E0308`.

// Automated tests (`cargo test -p l04-functions-and-expressions`).
// `#[test]` marks each test; `assert_eq!` checks both sides match.
#[cfg(test)]
mod tests {
    use super::{add, area, double, double_then_add_one, order_total_cents, perimeter};

    #[test]
    fn room_geometry_helpers() {
        assert_eq!(area(6, 4), 24);
        assert_eq!(perimeter(6, 4), 20);
        assert_eq!(area(0, 9), 0);
    }

    #[test]
    fn block_expression_computes_order_total() {
        assert_eq!(order_total_cents(300, 3, 150), 950);
        assert_eq!(order_total_cents(500, 1, 0), 400);
    }

    #[test]
    fn composed_functions_evaluate_inner_first() {
        assert_eq!(double(7), 14);
        assert_eq!(add(14, 1), 15);
        assert_eq!(double_then_add_one(7), 15);
    }
}
