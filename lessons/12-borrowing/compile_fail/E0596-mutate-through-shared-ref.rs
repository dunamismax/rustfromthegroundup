// Compiler-error example for Lesson 12 (E0596).
//
// What is wrong: `&String` is a shared (read-only) reference. Calling
// `.push_str("!")` requires mutating the `String`, which is forbidden through
// an immutable reference (error E0596).
//
// Fix: either build and return a new `String` (`format!("{text}!")`) when you
// only need to borrow, or pass a mutable reference (`&mut String`, Lesson 13)
// when you want to modify the caller's string in place.

fn append_bang(text: &String) {
    text.push_str("!");
}

fn main() {
    let greeting = String::from("Hello");
    append_bang(&greeting);
    println!("{greeting}");
}
