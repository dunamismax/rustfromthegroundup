// Compile-fail example for Lesson 54: Unsafe Rust.
//
// What is wrong: dereferencing a raw pointer (`*const i32`) outside an
// `unsafe` block triggers E0133 because the compiler cannot verify that the
// pointer is non-null, aligned, and still pointing to live memory.
//
// Fix: verify the safety invariant and wrap the dereference in an `unsafe`
// block with a `// SAFETY:` comment explaining why the dereference is valid.

fn main() {
    let number = 42;
    let ptr: *const i32 = &raw const number;

    let value = *ptr;
    println!("{value}");
}
