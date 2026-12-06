// Compiler-error example for Lesson 4 (E0061).
//
// What is wrong: `add` declares 2 parameters (`a` and `b`), but `main` calls
// `add(5)` with only 1 argument, causing error E0061.
//
// Fix: pass both arguments, for example `add(5, 3)`.

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", add(5));
}
