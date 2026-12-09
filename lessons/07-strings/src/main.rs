//! # Lesson 7: Strings
//!
//! Part 1: First Steps. First published 2026-12-09.
//!
//! Understanding the two main string types (`String` and `&str`), building
//! growable strings with `push_str`, `push`, and `format!`, why Rust stores
//! text as UTF-8 bytes, how `len()` differs from `chars().count()`, and why
//! indexing a string with `s[0]` is not allowed.
//!
//! Run it with: `cargo run -p l07-strings`

// --- LESSON START ---

// --- Part 1: `&str` vs `String` ---
//
// Rust has two string types you will see everywhere:
//
// 1. `&str` (pronounced "string slice"): a STRING SLICE is a borrowed,
//    read-only view into UTF-8 text. Every string literal like `"hello"` has
//    type `&str`. Its text is baked right into your program and cannot grow.
// 2. `String`: a growable, mutable text value that owns its UTF-8 bytes in
//    memory (Part 2 explains ownership in detail). You used `String::new()`
//    in Lesson 6 as a buffer for reading lines.
//
// Functions that only need to READ text usually take `&str`, because both
// string literals (`"Ada"`) and `&String` values work with `&str` parameters.
// Functions that BUILD brand-new text return `String`.

// --- Part 2: Building Strings (`String::new`, `push_str`, `push`) ---
//
// CONCATENATION (joining pieces of text together) into a `String` works step
// by step with two methods:
// - `.push_str(&str)` appends a string slice (zero or more characters).
// - `.push(char)` appends a single `char` (written in single quotes).
fn build_badge(name: &str, role: &str) -> String {
    let mut badge = String::new();
    badge.push('[');
    badge.push_str(name);
    badge.push_str(" | ");
    badge.push_str(role);
    badge.push(']');
    badge
}

// `String::from("...")` creates an owned `String` starting from a `&str`.
// When you want to combine text and numbers cleanly without mutating an
// existing string, the `format!` macro works just like `println!`, except it
// returns a new `String` instead of printing to the screen.
fn format_progress(name: &str, lessons_done: u32) -> String {
    format!("{name}: {lessons_done} lessons complete")
}

// --- Part 3: UTF-8 Bytes vs Unicode Characters ---
//
// Every Rust string is guaranteed to be valid UTF-8 -- a compact encoding of
// Unicode text into a sequence of BYTES (`u8`, 8-bit values from 0 to 255).
//
// In UTF-8, a single UNICODE SCALAR VALUE (one `char`) takes between 1 and 4
// bytes:
// - Plain ASCII letters like `'R'` take 1 byte.
// - Accented Latin letters like `'é'` take 2 bytes.
// - Many scripts (such as `'中'`) take 3 bytes.
// - Emoji like `'🎵'` take 4 bytes.
//
// Because of this:
// - `text.len()` returns the number of BYTES, NOT characters!
// - `text.chars().count()` walks the UTF-8 text one `char` at a time and
//   counts how many Unicode scalar values are inside.
fn byte_count(text: &str) -> usize {
    text.len()
}

fn char_count(text: &str) -> usize {
    text.chars().count()
}

// --- Part 4: Why `s[0]` Is Not Allowed ---
//
// In many languages, `word[0]` gives the first character. Rust deliberately
// forbids indexing a `String` or `&str` with an integer (error `E0277`),
// because UTF-8 characters have variable byte widths:
// - Returning byte `0` would hand back half of a multi-byte character.
// - Walking to the Nth character on every `s[n]` would be secretly slow.
//
// Instead, Rust asks you to be explicit:
// - Use `for ch in text.chars()` to inspect each character safely.
// - Use `for byte in text.bytes()` when you truly want raw UTF-8 bytes.
// - Use methods like `.starts_with(...)`, `.ends_with(...)`, and
//   `.contains(...)` for common checks.
fn count_char(text: &str, target: char) -> usize {
    let mut matches: usize = 0;
    for ch in text.chars() {
        if ch == target {
            matches += 1;
        }
    }
    matches
}

fn first_char_is(text: &str, expected: char) -> bool {
    text.starts_with(expected)
}

fn describe_utf8(text: &str) {
    println!(
        "'{text}': {} bytes, {} chars",
        byte_count(text),
        char_count(text)
    );
}

fn main() {
    // `&str` string literal vs owned `String`:
    let label: &str = "Rust";
    let mut greeting = String::from("Hello, ");
    greeting.push_str(label);
    greeting.push('!');
    println!("{greeting}");

    let badge = build_badge("Ada", "learner");
    println!("Badge: {badge}");

    let progress = format_progress("Ada", 7);
    println!("{progress}");

    // Compare UTF-8 byte length with character count:
    describe_utf8("Rust");
    describe_utf8("café");
    describe_utf8("🎵");

    // Raw UTF-8 bytes of "café": 'c'(99), 'a'(97), 'f'(102), 'é'(195, 169).
    print!("UTF-8 bytes of 'café':");
    for byte in "café".bytes() {
        print!(" {byte}");
    }
    println!();

    // Walking characters explicitly with `chars()`:
    let word = "Mississippi";
    let s_count = count_char(word, 's');
    println!("Count of 's' in '{word}': {s_count}");
    println!("Does '{word}' start with 'M'? {}", first_char_is(word, 'M'));
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `&str` is a borrowed, read-only string slice (including string literals);
//   `String` is an owned, growable UTF-8 string.
// - Build a `String` with `String::new()` / `String::from(...)`, `.push_str()`,
//   `.push()`, or the `format!` macro.
// - All Rust strings are valid UTF-8: a single character can take 1 to 4 bytes.
// - `.len()` counts UTF-8 bytes; `.chars().count()` counts characters (`char`).
// - Indexing a string with `s[0]` fails to compile (`E0277`) to prevent
//   splitting multi-byte UTF-8 characters. Use `.chars()`, `.bytes()`, or
//   methods like `.starts_with()` instead.

// Automated tests (`cargo test -p l07-strings`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{build_badge, byte_count, char_count, count_char, first_char_is, format_progress};

    #[test]
    fn builds_badge_with_push_and_push_str() {
        assert_eq!(build_badge("Ada", "learner"), "[Ada | learner]");
        assert_eq!(build_badge("", "guest"), "[ | guest]");
    }

    #[test]
    fn formats_progress_without_mutating_inputs() {
        let name = String::from("Grace");
        let summary = format_progress(&name, 7);
        assert_eq!(summary, "Grace: 7 lessons complete");
        assert_eq!(name, "Grace");
    }

    #[test]
    fn distinguishes_utf8_bytes_from_chars() {
        // ASCII: 1 byte per char.
        assert_eq!(byte_count("Rust"), 4);
        assert_eq!(char_count("Rust"), 4);

        // 'é' takes 2 UTF-8 bytes.
        assert_eq!(byte_count("café"), 5);
        assert_eq!(char_count("café"), 4);

        // '🎵' takes 4 UTF-8 bytes.
        assert_eq!(byte_count("🎵"), 4);
        assert_eq!(char_count("🎵"), 1);

        assert_eq!(byte_count(""), 0);
        assert_eq!(char_count(""), 0);
    }

    #[test]
    fn counts_and_checks_characters_safely() {
        assert_eq!(count_char("Mississippi", 's'), 4);
        assert_eq!(count_char("café café", 'é'), 2);
        assert_eq!(count_char("", 'a'), 0);
        assert!(first_char_is("café", 'c'));
        assert!(first_char_is("🎵 note", '🎵'));
        assert!(!first_char_is("", 'a'));
    }
}
