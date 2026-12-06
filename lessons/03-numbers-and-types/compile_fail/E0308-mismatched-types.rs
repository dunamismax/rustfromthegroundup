// Compiler-error example for Lesson 3 (E0308).
//
// What is wrong: `count` has type `i32`, and `exact` expects `f64`. Rust does
// not silently convert between numeric types, so assigning `count` directly to
// `exact` fails with error E0308 ("mismatched types").
//
// Fix: convert explicitly with `let exact: f64 = count as f64;`.

fn main() {
    let count: i32 = 7;
    let exact: f64 = count;
    println!("{exact}");
}
