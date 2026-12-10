//! # Exercise 2: Quoted CSV Field Round-Trip
//!
//! Implement `quote_csv_field(field: &str) -> String` (wrapping `field` in
//! double quotes and doubling every inner `"` into `""`) and
//! `unquote_csv_field(encoded: &str) -> Option<String>` (reversing the process
//! and returning `None` for missing outer quotes or an unescaped single `"`).

#[must_use]
pub fn quote_csv_field(field: &str) -> String {
    let mut out = String::with_capacity(field.len() + 2);
    out.push('"');
    for ch in field.chars() {
        if ch == '"' {
            out.push_str("\"\"");
        } else {
            out.push(ch);
        }
    }
    out.push('"');
    out
}

#[must_use]
pub fn unquote_csv_field(encoded: &str) -> Option<String> {
    let inner = encoded.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();

    while let Some(ch) = chars.next() {
        if ch == '"' {
            // Every inner quote must appear as an escaped pair `""`.
            if chars.next() != Some('"') {
                return None;
            }
            out.push('"');
        } else {
            out.push(ch);
        }
    }
    Some(out)
}
