// Compiler-error example for Lesson 13 (E0499).
//
// What is wrong: `first` and `second` are two mutable references (`&mut String`)
// to the same owner (`text`) that are BOTH alive at the same time because
// `first` is still used after `second` is created. Rust allows at most ONE
// active mutable reference to a value at a time (error E0499).
//
// Fix: finish using `first` before creating `second`, so the two mutable
// borrows do not overlap.

fn main() {
    let mut text = String::from("Rust");
    let first = &mut text;
    let second = &mut text;
    first.push_str(" is");
    second.push_str(" safe");
    println!("{text}");
}
