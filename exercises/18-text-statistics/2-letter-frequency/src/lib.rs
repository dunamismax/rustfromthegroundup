//! # Exercise 2: Letter Frequency Using Mutable Array Borrows
//!
//! Implement two zero-allocation letter-counting functions:
//! - `tally_ascii_letters(text: &str, counts: &mut [usize; 26])`: increment
//!   `counts[0]` for `'a'`/`'A'` through `counts[25]` for `'z'`/`'Z'`,
//!   ignoring non-ASCII-letter bytes.
//! - `most_common_letter(counts: &[usize; 26]) -> (char, usize)`: return the
//!   lowercase letter and count with the highest frequency (breaking ties
//!   alphabetically), or `(' ', 0)` if every count is `0`.

pub fn tally_ascii_letters(text: &str, counts: &mut [usize; 26]) {
    let _ = text;
    let _ = counts;
    todo!()
}

pub fn most_common_letter(counts: &[usize; 26]) -> (char, usize) {
    let _ = counts;
    todo!()
}
