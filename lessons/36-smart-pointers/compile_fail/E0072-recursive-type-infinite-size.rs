// Compile-fail example for Lesson 36: recursive type with infinite size (`E0072`).
// What is wrong: `List::Cons` stores another `List` directly by value, so Rust
// cannot calculate a finite stack size for `List`.
// Fix: wrap the recursive `List` in `Box<List>`, which has a fixed pointer size.

enum List {
    Cons(i32, List),
    Nil,
}

fn main() {
    let _list = List::Cons(1, List::Nil);
}
