//! # Exercise 2: Parse a Quoted String with Escapes
//!
//! Implement `parse_quoted(input: &str) -> Result<String, String>`:
//! - Require `input` to start with `'"'`.
//! - Scan left-to-right in a single pass, decoding `\"` -> `'"'`, `\\` -> `'\\'`,
//!   `\n` -> `'\n'`, and `\t` -> `'\t'`.
//! - Return an error on any other escape sequence (such as `\q`), on an
//!   unclosed quote, or on any non-whitespace characters after the closing `'"'`
//!   unless they begin with `'#'` or `';'`.

pub fn parse_quoted(input: &str) -> Result<String, String> {
    let mut chars = input.char_indices();
    match chars.next() {
        Some((_, '"')) => {}
        _ => return Err(String::from("expected opening '\"'")),
    }

    let mut out = String::new();
    while let Some((idx, ch)) = chars.next() {
        match ch {
            '"' => {
                let tail = input[idx + 1..].trim();
                if !tail.is_empty() && !tail.starts_with('#') && !tail.starts_with(';') {
                    return Err(format!("unexpected trailing characters '{tail}'"));
                }
                return Ok(out);
            }
            '\\' => {
                let Some((_, esc)) = chars.next() else {
                    return Err(String::from("unclosed quoted string after '\\'"));
                };
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    other => return Err(format!("unknown escape sequence '\\{other}'")),
                }
            }
            other => out.push(other),
        }
    }

    Err(String::from("unclosed quoted string"))
}
