// Compiler-error example for Lesson 6 (E0284).
//
// What is wrong: `.parse()` can produce many different types (`i32`, `u64`,
// `f64`, ...). Passing `"42".trim().parse()` without a type annotation or
// turbofish gives rustc no way to know which type to parse into (error E0284).
//
// Fix: specify the target type with turbofish (`.parse::<i32>()`) or a type
// annotation on the `let` binding.

fn main() {
    let parsed = "42".trim().parse();
    let _ = parsed.is_ok();
}
