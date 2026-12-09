//! # Exercise 3: Fix Mutating a `String` While a Slice Is Alive (`E0502`)
//!
//! This starter fails to compile with error `E0502` because `first` borrows a
//! slice of `line`, `line.clear()` tries to mutate `line`, and `first.len()`
//! still uses the slice afterward. Run
//! `cargo check -p x14-3-e0502-fix-sliced-mutation`, read the error, and
//! compute `first.len()` BEFORE calling `line.clear()` so the slice's borrow
//! ends first.

fn first_token(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b' ' {
            return &text[..index];
        }
        index += 1;
    }
    text
}

pub fn first_token_len_then_clear(line: &mut String) -> usize {
    // Measure the slice first so the shared borrow ends before `line.clear()`.
    let len = first_token(line).len();
    line.clear();
    len
}
