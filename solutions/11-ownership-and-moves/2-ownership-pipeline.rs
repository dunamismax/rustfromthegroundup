//! # Exercise 2: Chain Ownership Through a Pipeline
//!
//! Implement `make_banner`: take ownership of a `String` named `raw`, trim
//! surrounding whitespace into a new owned `String` (`String::from(raw.trim())`),
//! and return a formatted banner `String` wrapped like `"=== <trimmed> ==="`.

fn wrap_markers(mut text: String) -> String {
    text.push_str(" ===");
    format!("=== {text}")
}

pub fn make_banner(raw: String) -> String {
    // Move ownership through each stage; `raw` is freed at the end of `make_banner`.
    let trimmed = String::from(raw.trim());
    wrap_markers(trimmed)
}
