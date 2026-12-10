//! # Exercise 2: Quoted CSV Field Round-Trip
//!
//! Implement `quote_csv_field(field: &str) -> String` (wrapping `field` in
//! double quotes and doubling every inner `"` into `""`) and
//! `unquote_csv_field(encoded: &str) -> Option<String>` (reversing the process
//! and returning `None` for missing outer quotes or an unescaped single `"`).

#[must_use]
pub fn quote_csv_field(_field: &str) -> String {
    todo!("wrap field in double quotes and escape inner quotes as doubled quotes")
}

#[must_use]
pub fn unquote_csv_field(_encoded: &str) -> Option<String> {
    todo!("strip outer quotes, unescape doubled quotes, and return None on malformed input")
}
