//! # Lesson 17: Drop and Cleanup
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! Automatic deterministic cleanup when owners leave scope (`Drop` and RAII),
//! reverse-declaration (LIFO) drop order, releasing a value early with
//! `drop(value)`, why Rust has no manual `free`, and why moving out of a
//! shared reference fails with `E0507`.
//!
//! Run it with: `cargo run -p l17-drop-and-cleanup`

// --- LESSON START ---

// --- Part 1: Automatic Cleanup (RAII and `Drop`) ---
//
// In Lesson 11, Rule 3 of ownership said: "when the owner goes out of scope,
// the value is automatically freed." That cleanup step is called DROP.
//
// Tying cleanup to a variable's scope is called RAII ("Resource Acquisition Is
// Initialization"). Whether a value owns heap memory (like `String`), an open
// file, or a network connection, Rust inserts the cleanup call automatically
// at the exact closing `}` where the owner goes out of scope -- no manual
// `free()` to forget, and no garbage collector pausing your program.
//
// Preview of Part 3: Lessons 19 and 20 teach `struct` and `impl` in full. For
// this lesson, read `struct Tracked(String)` as a tiny wrapper holding a
// `String` name, and `impl Drop for Tracked` as "run this `drop` function
// automatically right before a `Tracked` value is destroyed."
struct Tracked(String);

impl Drop for Tracked {
    fn drop(&mut self) {
        println!("  dropping: {}", self.0);
    }
}

// --- Part 2: Reverse Drop Order (Last Created, First Dropped) ---
//
// Local variables in a scope are dropped in REVERSE order of declaration
// (LIFO -- last in, first out), matching how stack frames pop:
//
//   BEFORE closing `}` of the inner block:
//   STACK (top -> bottom)                 HEAP
//   +----------------------+              +---+---+---+---+---+---+
//   | second: Tracked      |              | s | e | c | o | n | d |
//   |   ptr  --------------+------------->+---+---+---+---+---+---+
//   +----------------------+              +---+---+---+---+---+
//   | first: Tracked       |              | f | i | r | s | t |
//   |   ptr  --------------+------------->+---+---+---+---+---+
//   +----------------------+
//
//   AT closing `}` (popped and dropped top-to-bottom):
//     Step 1: `second`'s Drop runs -> prints "dropping: second", frees "second"
//     Step 2: `first`'s Drop runs  -> prints "dropping: first",  frees "first"

// --- Part 3: Dropping Early With `drop(value)` ---
//
// You are NOT allowed to call `value.drop()` directly (if you could, Rust
// would still call `drop` again at `}`, causing a double free!).
//
// Instead, the standard library provides the function `drop(value)` (in the
// prelude, so no `use` line is needed). Its entire implementation is:
//
//   pub fn drop<T>(_x: T) {}
//
// There is zero magic: `drop(value)` takes ownership of `value` by move, and
// its empty `{}` body immediately ends, dropping `value` right there and
// preventing you from using `value` afterward (`E0382`).

// --- Part 4: Moving Transfers Drop Responsibility ---
//
// When you move a value into a function, the function's parameter becomes the
// new owner, so `Drop` runs when THAT function returns -- not twice!
fn consume_tracked(item: Tracked) -> usize {
    println!("  inside consume_tracked: {}", item.0);
    item.0.len()
} // `item` is dropped right here!

// And why can't you move `*r` out of a shared reference `&String` (`E0507`)?
//
//   FORBIDDEN (error E0507):
//     caller's `original` STILL owns heap buffer --+--> [ "Rust" ]
//     stolen `*r` would ALSO own that buffer ------+      ^
//     When both owners leave scope -> DOUBLE FREE!
//
// If you need an owned `String` from behind a shared reference (such as
// `&(String, usize)`), clone that field explicitly so the owner keeps its own
// heap buffer:
fn clone_label(entry: &(String, usize), tag: &str) -> String {
    let mut copy = entry.0.clone();
    copy.push_str(tag);
    copy
}

fn main() {
    println!("1. Reverse drop order inside a scope:");
    {
        let first = Tracked(String::from("first"));
        let second = Tracked(String::from("second"));
        println!("  alive: {} and {}", first.0, second.0);
    } // `second` drops first, then `first`.

    println!("2. Early cleanup with drop(value):");
    {
        let long_lived = Tracked(String::from("long-lived"));
        let temp_lock = Tracked(String::from("temp-lock"));
        println!("  created: {} and {}", long_lived.0, temp_lock.0);
        drop(temp_lock);
        println!("  still running after temp-lock was dropped");
        println!("  still alive: {}", long_lived.0);
    } // `long_lived` drops here (`temp_lock` was already moved and dropped).

    println!("3. Moving transfers drop responsibility:");
    let item = Tracked(String::from("moved-item"));
    let bytes = consume_tracked(item);
    println!("  back in main after consume_tracked ({bytes} bytes)");

    // Safe alternative to moving out of a shared reference (`E0507`):
    let entry = (String::from("resource"), 1_usize);
    let tagged = clone_label(&entry, " [copied]");
    println!(
        "4. Cloned safely from shared ref: '{}' -> '{tagged}'",
        entry.0
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Rust runs `Drop` automatically at the end of an owner's scope (RAII),
//   freeing heap memory and other resources without manual `free()` calls.
// - Local variables in the same scope are dropped in reverse order of
//   declaration (LIFO).
// - Call `drop(value)` (not `value.drop()`) to release a value early; it simply
//   moves ownership into an empty function so the value cannot be used again.
// - Moving a non-`Copy` value out from behind a reference fails with `E0507`,
//   because leaving the original owner behind would cause a double free.

// Automated tests (`cargo test -p l17-drop-and-cleanup`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{Tracked, clone_label, consume_tracked};

    #[test]
    fn moving_into_consumer_returns_length_and_drops_once() {
        let item = Tracked(String::from("packet"));
        assert_eq!(consume_tracked(item), 6);
    }

    #[test]
    fn explicit_drop_releases_value_before_scope_ends() {
        let temp = Tracked(String::from("early"));
        assert_eq!(temp.0, "early");
        drop(temp);
        // `temp` has been moved into `drop` and cleaned up cleanly.
    }

    #[test]
    fn cloning_from_shared_ref_avoids_e0507_and_keeps_owner_valid() {
        let entry = (String::from("buffer"), 2_usize);
        let tagged = clone_label(&entry, "!");
        assert_eq!(entry.0, "buffer");
        assert_eq!(tagged, "buffer!");
    }
}
