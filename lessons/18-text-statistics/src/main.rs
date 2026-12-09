//! # Lesson 18: Text Statistics (Part 2 Project)
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! A complete text statistics tool (lines, words, characters, longest word,
//! and most common ASCII letter) built entirely from borrows, mutable slices,
//! lifetimes, and stack arrays -- owning one single input `String` buffer with
//! zero `.clone()` calls.
//!
//! Run it with: `cargo run -p l18-text-statistics`

// --- LESSON START ---

use std::io::{self, BufRead, Write};

// --- Ownership Architecture: One Buffer, Zero Clones ---
//
// Everything in Part 2 comes together here:
//   1. `main` allocates ONE owned `String` (`text`) to hold all stdin bytes.
//   2. Every analysis function borrows `&str` (or `&mut [usize; 26]` on the
//      stack) -- never cloning the text or allocating extra strings for words.
//   3. `longest_word(&text)` returns a `&str` slice pointing directly into
//      `text`'s heap buffer.
//   4. When `main` ends, `Drop` frees that single heap buffer automatically.
//
//   STACK (main frame)                    HEAP (single String buffer)
//   +---------------------+               +----------------------------------+
//   | text: String        |               | "Rust owns memory cleanly.\n..." |
//   |   ptr --------------+-------------->|        ^        ^                |
//   |   len, cap          |               +--------|--------|----------------+
//   +---------------------+                        |        |
//   | best: &str          |                        |        |
//   |   ptr --------------+------------------------+        |
//   |   len = 9           |   (zero-copy slice inside `text`!)
//   +---------------------+
//   | counts: [usize; 26] |   (26 letter counters directly on the stack!)
//   +---------------------+

// Reads all available text from `reader` into one owned `String`, exiting
// cleanly on EOF (`Ok(0)`) or any read error without panicking.
fn read_all_text(reader: &mut impl BufRead) -> String {
    let mut text = String::new();
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => text.push_str(&line),
        }
    }

    text
}

// Counts lines in a borrowed `&str`. Returns 0 for empty input.
fn count_lines(text: &str) -> usize {
    let mut lines: usize = 0;
    for _line in text.lines() {
        lines += 1;
    }
    lines
}

// Counts Unicode scalar values (`char`) in a borrowed `&str`.
fn count_chars(text: &str) -> usize {
    let mut chars: usize = 0;
    for _ch in text.chars() {
        chars += 1;
    }
    chars
}

// Counts whitespace-separated tokens in `text`.
// `split_whitespace()` yields borrowed `&str` slices directly inside `text`
// with zero heap allocation.
fn count_words(text: &str) -> usize {
    let mut words: usize = 0;
    for _word in text.split_whitespace() {
        words += 1;
    }
    words
}

// Strips leading and trailing punctuation from a word slice by finding the
// byte offsets of its first and last alphanumeric characters, then returning
// a sub-slice `&word[start..end]` with zero allocation.
fn trim_punctuation(word: &str) -> &str {
    let mut start = word.len();
    let mut end = 0;

    for (byte_index, ch) in word.char_indices() {
        if ch.is_alphanumeric() {
            if start == word.len() {
                start = byte_index;
            }
            end = byte_index + ch.len_utf8();
        }
    }

    if start < end { &word[start..end] } else { "" }
}

// Explicit lifetime `'a` (Lesson 16): compares two borrowed word slices by
// character count and returns the longer one (`left` wins ties).
fn longer_word<'a>(left: &'a str, right: &'a str) -> &'a str {
    if count_chars(right) > count_chars(left) {
        right
    } else {
        left
    }
}

// Finds the longest punctuation-trimmed word in `text` and returns it as a
// `&str` slice directly borrowing from `text` (or `""` if none exist).
fn longest_word(text: &str) -> &str {
    let mut best = "";
    for raw_word in text.split_whitespace() {
        let cleaned = trim_punctuation(raw_word);
        if !cleaned.is_empty() {
            best = longer_word(best, cleaned);
        }
    }
    best
}

// Tallies ASCII letters `'a'..='z'` (case-insensitively) into a stack-allocated
// 26-element array borrowed mutably (`&mut [usize; 26]`).
fn tally_ascii_letters(text: &str, counts: &mut [usize; 26]) {
    for byte in text.bytes() {
        if byte.is_ascii_alphabetic() {
            let lower = byte.to_ascii_lowercase();
            let index = usize::from(lower - b'a');
            counts[index] += 1;
        }
    }
}

// Scans the borrowed 26-element tally and returns `(letter, count)` for the
// most frequent ASCII letter (alphabetical tie-break), or `(' ', 0)` if none.
fn most_common_letter(counts: &[usize; 26]) -> (char, usize) {
    let mut best_letter = ' ';
    let mut best_count: usize = 0;
    let mut index: usize = 0;

    while index < counts.len() {
        if counts[index] > best_count {
            best_count = counts[index];
            best_letter = (b'a' + u8::try_from(index).expect("index is 0..26")) as char;
        }
        index += 1;
    }

    (best_letter, best_count)
}

// Writes the complete statistics report by borrowing `text` read-only.
fn write_report(text: &str, out: &mut impl Write) {
    let lines = count_lines(text);
    let words = count_words(text);
    let chars = count_chars(text);
    let best_word = longest_word(text);

    let mut counts: [usize; 26] = [0; 26];
    tally_ascii_letters(text, &mut counts);
    let (top_letter, top_count) = most_common_letter(&counts);

    let _ = writeln!(out, "=== Text Statistics ===");
    let _ = writeln!(out, "Bytes: {}", text.len());
    let _ = writeln!(out, "Characters: {chars}");
    let _ = writeln!(out, "Lines: {lines}");
    let _ = writeln!(out, "Words: {words}");

    if best_word.is_empty() {
        let _ = writeln!(out, "Longest word: (none)");
    } else {
        let _ = writeln!(
            out,
            "Longest word: '{best_word}' ({} chars)",
            count_chars(best_word)
        );
    }

    if top_count == 0 {
        let _ = writeln!(out, "Most common letter: (none)");
    } else {
        let _ = writeln!(out, "Most common letter: '{top_letter}' ({top_count})");
    }
}

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    let text = read_all_text(&mut reader);
    write_report(&text, &mut out);
} // `text` is dropped here and its single heap buffer is freed automatically.

// --- LESSON END ---

// KEY TAKEAWAYS:
// - One owned `String` plus borrowed `&str` slices and a stack `[usize; 26]`
//   array can power an entire text analysis tool with zero `.clone()` calls.
// - Returning `&str` from `longest_word(text: &str) -> &str` points directly
//   into the caller's input buffer, protected by the borrow checker.
// - Combining `&str` (shared readers), `&mut [usize; 26]` (one stack writer),
//   explicit lifetimes (`longer_word<'a>`), and deterministic `Drop` produces
//   fast, memory-safe Rust without manual memory management.

// Automated tests (`cargo test -p l18-text-statistics`): `#[test]` marks each
// test function, `assert_eq!` checks equality, and `Vec::new()` is an in-memory
// byte buffer (Lesson 24) used here to capture printed output in tests.
#[cfg(test)]
mod tests {
    use super::{
        count_chars, count_lines, count_words, longest_word, most_common_letter, read_all_text,
        tally_ascii_letters, trim_punctuation, write_report,
    };

    #[test]
    fn analyzes_multiline_prose_using_borrows_and_slices() {
        let sample = "Rust owns memory cleanly.\nBorrowing and slices avoid extra clones!\n";
        assert_eq!(count_lines(sample), 2);
        assert_eq!(count_words(sample), 10);
        assert_eq!(count_chars(sample), sample.len());
        assert_eq!(longest_word(sample), "Borrowing");

        let mut counts = [0_usize; 26];
        tally_ascii_letters(sample, &mut counts);
        assert_eq!(most_common_letter(&counts), ('o', 6));
    }

    #[test]
    fn handles_punctuation_unicode_and_ties_cleanly() {
        assert_eq!(trim_punctuation("...hello!"), "hello");
        assert_eq!(trim_punctuation("???"), "");
        assert_eq!(longest_word("...cat, dog!"), "cat");
        assert_eq!(longest_word("caf\u{00e9} tea"), "caf\u{00e9}");

        let mut counts = [0_usize; 26];
        tally_ascii_letters("Bb Aa", &mut counts);
        assert_eq!(most_common_letter(&counts), ('a', 2));
    }

    #[test]
    fn handles_empty_and_symbol_only_input_without_panicking() {
        let mut empty_reader = "".as_bytes();
        let empty = read_all_text(&mut empty_reader);
        assert_eq!(empty, "");

        let mut report = Vec::new();
        write_report(&empty, &mut report);
        let text = String::from_utf8(report).expect("report is valid UTF-8");
        assert!(text.contains("Lines: 0"));
        assert!(text.contains("Words: 0"));
        assert!(text.contains("Longest word: (none)"));
        assert!(text.contains("Most common letter: (none)"));

        let mut symbol_reader = "!!! 12345 ???\r\n   ---\r\n".as_bytes();
        let symbols = read_all_text(&mut symbol_reader);
        let mut sym_report = Vec::new();
        write_report(&symbols, &mut sym_report);
        let sym_text = String::from_utf8(sym_report).expect("report is valid UTF-8");
        assert!(sym_text.contains("Lines: 2"));
        assert!(sym_text.contains("Longest word: '12345' (5 chars)"));
        assert!(sym_text.contains("Most common letter: (none)"));
    }
}
