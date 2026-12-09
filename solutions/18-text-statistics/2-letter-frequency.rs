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
    for byte in text.bytes() {
        if byte.is_ascii_alphabetic() {
            let index = usize::from(byte.to_ascii_lowercase() - b'a');
            counts[index] += 1;
        }
    }
}

pub fn most_common_letter(counts: &[usize; 26]) -> (char, usize) {
    let mut best_letter = ' ';
    let mut best_count: usize = 0;
    let mut index: usize = 0;

    while index < counts.len() {
        // Strict `>` keeps the alphabetically earlier letter on a tie.
        if counts[index] > best_count {
            best_count = counts[index];
            best_letter = (b'a' + u8::try_from(index).expect("index is 0..26")) as char;
        }
        index += 1;
    }

    (best_letter, best_count)
}
