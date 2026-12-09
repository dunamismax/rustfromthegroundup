// Compiler-error example for Lesson 16 (E0597).
//
// What is wrong: `temp` is owned inside the inner `{ ... }` block, so its heap
// buffer is freed at the closing `}`. Assigning `r = temp.as_str()` and then
// printing `r` outside the block would read freed memory (a dangling
// reference), so the borrow checker rejects it with error E0597.
//
// Fix: declare `temp` in the same outer scope as `r` (so the owner lives at
// least as long as the reference), or move ownership of the `String` out
// instead of borrowing it.

fn main() {
    let r: &str;
    {
        let temp = String::from("short-lived");
        r = temp.as_str();
    }
    println!("{r}");
}
