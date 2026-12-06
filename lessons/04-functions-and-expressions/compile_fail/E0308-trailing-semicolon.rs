// Compiler-error example for Lesson 4 (E0308).
//
// What is wrong: the trailing semicolon after `n * 2;` turns the expression
// into a statement that evaluates to the unit type `()`, so `double` returns
// `()` instead of the promised `i32` (error E0308).
//
// Fix: remove the semicolon so the body reads `n * 2`.

fn double(n: i32) -> i32 {
    n * 2;
}

fn main() {
    println!("{}", double(5));
}
