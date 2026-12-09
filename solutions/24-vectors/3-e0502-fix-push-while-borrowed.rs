//! # Exercise 3: Fix Pushing to a `Vec` While Borrowed (`E0502`)
//!
//! This starter fails to compile with error `E0502` because `first` holds a
//! shared reference into `items` across `items.push(extra)`. Run
//! `cargo check -p x24-3-e0502-fix-push-while-borrowed`, read the compiler
//! error, and copy the `i32` value (`let first = items[0];`) before calling
//! `items.push(extra)`.

pub fn push_and_return_first(items: &mut Vec<i32>, extra: i32) -> i32 {
    if items.is_empty() {
        items.push(extra);
        return extra;
    }
    // `i32` is `Copy`, so copying the value releases any borrow before `push`.
    let first = items[0];
    items.push(extra);
    first
}
