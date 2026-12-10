//! # Exercise 2: Zero-Allocation Sanitizing with `Cow`
//!
//! Implement `sanitize_identifier` so it inspects `input`: if every character
//! is ASCII alphanumeric (`ch.is_ascii_alphanumeric()`) or `'_'`, return
//! `Cow::Borrowed(input)` without allocating. Otherwise return
//! `Cow::Owned(...)` with every disallowed character replaced by `'_'`.

use std::borrow::Cow;

/// Returns `Cow::Borrowed(input)` if already a clean ASCII identifier, or an
/// owned `String` with invalid characters replaced by `'_'`.
pub fn sanitize_identifier(input: &str) -> Cow<'_, str> {
    if input
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return Cow::Borrowed(input);
    }

    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    Cow::Owned(out)
}
