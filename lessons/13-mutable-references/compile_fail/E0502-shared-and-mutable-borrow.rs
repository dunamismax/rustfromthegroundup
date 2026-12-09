// Compiler-error example for Lesson 13 (E0502).
//
// What is wrong: `reader` holds a shared reference (`&String`) to `text`, and
// `writer` tries to take a mutable reference (`&mut String`) while `reader` is
// still going to be used later on the `println!` line. If `writer.push_str(...)`
// reallocated the heap buffer, `reader` would point at freed memory (error E0502).
//
// Fix: finish every read through `reader` BEFORE creating `writer`, or take a
// new shared reference after `writer` finishes mutating `text`.

fn main() {
    let mut text = String::from("Rust");
    let reader = &text;
    let writer = &mut text;
    writer.push_str("!");
    println!("{reader}");
}
