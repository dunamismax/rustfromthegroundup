//! # Lesson 11: Ownership and Moves
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! Rust's three ownership rules, why assigning a `String` moves ownership
//! instead of copying heap pointers, how values are freed automatically when
//! their owner leaves scope, and how ownership moves into and out of
//! functions.
//!
//! Run it with: `cargo run -p l11-ownership-and-moves`

// --- LESSON START ---

// --- Part 1: The Three Ownership Rules ---
//
// In Lesson 10 you saw that a `String` holds a 3-word header on the stack
// pointing to UTF-8 bytes on the heap. Who is responsible for freeing that
// heap buffer when it is no longer needed?
//
// Rust answers that question at compile time with OWNERSHIP -- three simple
// rules enforced on every value in every program:
//
//   1. Every value in Rust has a single OWNER (one variable).
//   2. There can only be ONE owner at a time.
//   3. When the owner goes out of scope, the value is automatically freed.
//
// Why only one owner? Imagine if `let second = first;` simply copied the
// stack header so BOTH `first` and `second` pointed at the same heap buffer:
// when both variables left scope, Rust would try to free the same memory
// twice -- a dangerous memory bug called a DOUBLE FREE.
//
// Instead, `let second = first;` performs a MOVE: ownership transfers to
// `second`, and the compiler marks `first` invalid.
//
//   BEFORE `let second = first;`:
//   STACK                                  HEAP
//   +--------------------+                 +---+---+---+---+
//   | first: String      |                 | R | u | s | t |
//   |   ptr  ------------+---------------->|   |   |   |   |
//   |   len  = 4         |                 +---+---+---+---+
//   |   cap  = 4         |
//   +--------------------+
//
//   AFTER `let second = first;` (ownership MOVES from `first` to `second`):
//   STACK                                  HEAP (untouched -- zero bytes copied!)
//   +--------------------+                 +---+---+---+---+
//   | first: [moved]     |                 | R | u | s | t |
//   +--------------------+            +--->|   |   |   |   |
//   | second: String     |            |    +---+---+---+---+
//   |   ptr  ------------+------------+
//   |   len  = 4         |
//   |   cap  = 4         |
//   +--------------------+
//
// Trying to use `first` after the move fails to compile with error `E0382`.

// --- Part 2: Moving Ownership Out of and Into Functions ---
//
// Returning a `String` from a function MOVES ownership out to the caller.
fn create_greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

// Passing a `String` by value MOVES ownership into `text`. When
// `consume_and_measure` ends, `text` leaves scope and its heap buffer is
// freed automatically right there!
//
//   BEFORE `}` of `consume_and_measure`:
//     text (OWNER) -----> HEAP ["Hello, Ada!"]
//
//   AFTER `}` of `consume_and_measure`:
//     text popped from stack; heap buffer freed ONCE automatically.
fn consume_and_measure(text: String) -> usize {
    text.len()
}

// To transform a `String` and let the caller keep using it, a function can
// take ownership (`mut text: String`), modify it, and return ownership back:
//
//   BEFORE calling `append_tag(msg, " [verified]")`:
//     main() owns `msg` -----> HEAP ["Hello, Ada!"]
//
//   DURING `append_tag(mut text, tag)`:
//     main()'s `msg` is moved (invalid)
//     append_tag() owns `text` -----> HEAP ["Hello, Ada! [verified]"]
//
//   AFTER `append_tag` returns `text`:
//     append_tag() frame popped
//     main() owns `tagged` -----> HEAP ["Hello, Ada! [verified]"]
fn append_tag(mut text: String, tag: &str) -> String {
    text.push_str(tag);
    text
}

// Returning a tuple `(String, usize)` hands both a computed result AND
// ownership of the `String` back to the caller. (Notice how repetitive this
// gets -- Lesson 12 introduces borrowing with `&` to make this effortless!)
fn measure_and_return(text: String) -> (String, usize) {
    let length = text.len();
    (text, length)
}

fn main() {
    // 1. Move between two local variables:
    let first = String::from("Rust");
    let second = first;
    // `first` is now moved and cannot be read; `second` is the sole owner.
    println!("Moved string now owned by second: {second}");

    // 2. Contrast with fixed-size stack integers: `i32` has no heap buffer,
    //    so `let y = x;` copies the 4 bytes and both `x` and `y` stay valid!
    //    (Lesson 15 explains `Copy` types in full.)
    let x: i32 = 10;
    let y = x;
    println!("Stack integers after let y = x: x = {x}, y = {y}");

    // 3. Scope ends -> automatic cleanup:
    {
        let temporary = String::from("only alive in this inner block");
        println!("Inner scope owns: {temporary}");
    } // `temporary` goes out of scope here and its heap buffer is freed.

    // 4. Moving into a function (consumed and freed when the function returns):
    let one_shot = create_greeting("Ada");
    let byte_len = consume_and_measure(one_shot);
    println!("Consumed greeting length: {byte_len}");

    // 5. Moving into a function and receiving ownership back:
    let greeting = create_greeting("Ada");
    let tagged = append_tag(greeting, " [verified]");
    println!("After append_tag: {tagged}");

    let (returned, len) = measure_and_return(tagged);
    println!("Returned ownership: '{returned}' ({len} bytes)");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Every value has one owner; when the owner leaves scope, Rust frees its
//   memory automatically (no manual `free`, no double free).
// - Assigning or passing a heap-owning type like `String` MOVES ownership of
//   the 3-word header without copying heap bytes, and invalidates the old
//   variable (`E0382` if you try to use it again).
// - Small fixed-size stack types like `i32` are copied instead of moved
//   (Lesson 15 explains `Copy`).
// - Passing a `String` into a function moves ownership in; returning a `String`
//   moves ownership back out to the caller.

// Automated tests (`cargo test -p l11-ownership-and-moves`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{append_tag, consume_and_measure, create_greeting, measure_and_return};

    #[test]
    fn creates_and_consumes_owned_string() {
        let greeting = create_greeting("Ada");
        assert_eq!(greeting, "Hello, Ada!");
        let len = consume_and_measure(greeting);
        assert_eq!(len, 11);
    }

    #[test]
    fn moves_ownership_through_transform_and_back() {
        let greeting = create_greeting("Ada");
        let tagged = append_tag(greeting, " [verified]");
        assert_eq!(tagged, "Hello, Ada! [verified]");
    }

    #[test]
    fn returns_both_string_and_length_in_tuple() {
        let original = String::from("ownership");
        let (returned, len) = measure_and_return(original);
        assert_eq!(returned, "ownership");
        assert_eq!(len, 9);
    }
}
