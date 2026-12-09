// Compiler-error example for Lesson 15 (E0505).
//
// What is wrong: `view` borrows `name` as a `&String`, and `consume(name)`
// tries to MOVE `name` into `consume` (where it would be freed when `consume`
// returns) while `view` is still printed on the next line. Moving a value out
// from under an active reference fails with error E0505.
//
// Fix: either change `consume` to borrow `&str` instead of taking ownership,
// finish using `view` before calling `consume(name)`, or pass `name.clone()`
// when `consume` genuinely needs its own owned `String`.

fn consume(text: String) -> usize {
    text.len()
}

fn main() {
    let name = String::from("Rust");
    let view = &name;
    let len = consume(name);
    println!("{view} ({len} bytes)");
}
