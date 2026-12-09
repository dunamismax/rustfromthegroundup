// Compiler-error example for Lesson 17 (E0507).
//
// What is wrong: `text` is a shared reference (`&String`), meaning the caller
// still owns the `String` and will drop its heap buffer when the caller's
// scope ends. Trying to move `*text` out into a new owner would leave TWO
// owners responsible for dropping the same heap buffer (a double free), so
// Rust rejects it with error E0507.
//
// Fix: return `text.clone()` to allocate an independent owned `String`, or
// change the function to take `text: String` by value so ownership moves
// cleanly from the caller.

fn take_owned(text: &String) -> String {
    *text
}

fn main() {
    let name = String::from("Rust");
    let stolen = take_owned(&name);
    println!("{stolen}");
}
