// Compiler-error example for Lesson 2 (E0384).
//
// What is wrong: `score` was declared with `let`, so it is immutable. Trying
// to assign a new value (`score = 20;`) fails with error E0384.
//
// Fix: declare `let mut score = 10;` if `score` should change, or shadow it
// with `let score = 20;`.

fn main() {
    let score = 10;
    score = 20;
    println!("{score}");
}
