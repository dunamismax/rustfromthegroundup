// Compile-fail example for Lesson 37: binary operator `+` not implemented (`E0369`).
// What is wrong: `Step` does not implement `std::ops::Add`, so Rust rejects
// `a + b` with `E0369`.
// Fix: implement `std::ops::Add for Step` (with `type Output = Self`).

struct Step(i32);

fn main() {
    let a = Step(2);
    let b = Step(3);
    let total = a + b;
    println!("{}", total.0);
}
