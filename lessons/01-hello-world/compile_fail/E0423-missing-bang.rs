// Compiler-error example for Lesson 1 (E0423).
//
// What is wrong: `println` is a macro, not a regular function, so calling it
// without the trailing `!` makes rustc look for a function named `println` and
// fail with error E0423.
//
// Fix: add `!` after `println` so the line reads `println!("Hello, World!");`.

fn main() {
    println("Hello, World!");
}
