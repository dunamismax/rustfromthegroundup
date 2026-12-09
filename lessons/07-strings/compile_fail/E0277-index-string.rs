// Compiler-error example for Lesson 7 (E0277).
//
// What is wrong: Rust stores strings as UTF-8, where one character can take
// 1 to 4 bytes, so integer indexing like `word[0]` is forbidden (error E0277).
//
// Fix: iterate with `word.chars()`, inspect bytes explicitly with
// `word.bytes()`, or use a method such as `word.starts_with('c')`.

fn main() {
    let word = String::from("café");
    let first = word[0];
    println!("{first}");
}
