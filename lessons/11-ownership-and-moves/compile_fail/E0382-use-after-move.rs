// Compiler-error example for Lesson 11 (E0382).
//
// What is wrong: `let second = first;` moves ownership of the `String` from
// `first` to `second`. Reading `first` afterward is a use-after-move (E0382).
//
// Fix: read `second` instead of `first` (or borrow with `&` in Lesson 12, or
// explicitly `.clone()` in Lesson 15 when you truly need two heap copies).

fn main() {
    let first = String::from("Rust");
    let second = first;
    println!("{first}");
    println!("{second}");
}
