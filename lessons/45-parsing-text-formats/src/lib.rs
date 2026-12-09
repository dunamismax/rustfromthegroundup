//! # Lesson 45: Parsing Text Formats
//!
//! Part 5: Building Programs. First published 2026-12-09.
//!
//! Not every file on disk is JSON. Sometimes you need a hand-written parser for
//! a small configuration or domain-specific text format -- with precise 1-based
//! line and column diagnostics and zero panics on any untrusted byte sequence.
//! In this lesson you will build a complete, panic-free INI parser (`parse_ini`)
//! that Lesson 63 will later stress-test with property tests and `cargo-fuzz`.
//!
//! Run the built-in demo: `cargo run -p l45-parsing-text-formats`
//! Parse a file on disk:  `cargo run -p l45-parsing-text-formats -- lessons/45-parsing-text-formats/samples/server.ini`

// --- LESSON START ---

use std::collections::BTreeMap;
use std::fmt;

use thiserror::Error;

// =========================================================================
// 1. Source positions and structured parse errors
// =========================================================================
//
// A SOURCE SPAN records the exact 1-based `line` and 1-based character `col`
// where a syntax mistake begins, so users can jump straight to the problem.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, col {}", self.line, self.col)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ParseError {
    #[error("{span}: unclosed section header (expected ']')")]
    UnclosedSection { span: Span },

    #[error("{span}: section name cannot be empty")]
    EmptySectionName { span: Span },

    #[error("{span}: unexpected text '{found}' after ']'")]
    TrailingSectionText { span: Span, found: String },

    #[error("{span}: expected '=' after key")]
    MissingEquals { span: Span },

    #[error("{span}: key name cannot be empty")]
    EmptyKey { span: Span },

    #[error("{span}: invalid identifier '{name}' (use letters, digits, '_', '-', or '.')")]
    InvalidIdentifier { span: Span, name: String },

    #[error("{span}: duplicate key '{key}' in section '{section}'")]
    DuplicateKey {
        span: Span,
        section: String,
        key: String,
    },

    #[error("{span}: unclosed quoted string")]
    UnclosedQuote { span: Span },

    #[error("{span}: invalid escape sequence '\\{ch}'")]
    InvalidEscape { span: Span, ch: char },

    #[error("{span}: unexpected characters '{found}' after closing quote")]
    TrailingAfterQuote { span: Span, found: String },
}

// =========================================================================
// 2. Output data model (`BTreeMap` for deterministic ordering)
// =========================================================================

/// A parsed INI document mapping section names (`""` for top-level keys) to
/// sorted `key -> value` tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniDoc {
    pub sections: BTreeMap<String, BTreeMap<String, String>>,
}

impl IniDoc {
    /// Looks up `key` inside `section` (use `""` for top-level keys).
    #[must_use]
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections
            .get(section)
            .and_then(|table| table.get(key))
            .map(String::as_str)
    }
}

fn is_valid_ident(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
}

// Counts leading horizontal whitespace characters and returns `(col_offset, rest)`.
fn skip_leading_ws(s: &str) -> (usize, &str) {
    let mut skipped_chars = 0;
    for (byte_idx, ch) in s.char_indices() {
        if ch == ' ' || ch == '\t' {
            skipped_chars += 1;
        } else {
            return (skipped_chars, &s[byte_idx..]);
        }
    }
    (skipped_chars, "")
}

fn parse_section_line(line_num: usize, col_start: usize, text: &str) -> Result<String, ParseError> {
    // `text` starts with `'['`.
    let after_open = &text[1..];
    let Some(close_idx) = after_open.find(']') else {
        return Err(ParseError::UnclosedSection {
            span: Span {
                line: line_num,
                col: col_start,
            },
        });
    };

    let raw_name = &after_open[..close_idx];
    let (lead_ws, trimmed_start) = skip_leading_ws(raw_name);
    let name = trimmed_start.trim_end();
    if name.is_empty() {
        return Err(ParseError::EmptySectionName {
            span: Span {
                line: line_num,
                col: col_start + 1 + lead_ws,
            },
        });
    }
    if !is_valid_ident(name) {
        return Err(ParseError::InvalidIdentifier {
            span: Span {
                line: line_num,
                col: col_start + 1 + lead_ws,
            },
            name: name.to_string(),
        });
    }

    let after_close = &after_open[close_idx + 1..];
    let (tail_ws, tail) = skip_leading_ws(after_close);
    if !tail.is_empty() && !tail.starts_with('#') && !tail.starts_with(';') {
        let close_col = col_start + 1 + raw_name.chars().count();
        return Err(ParseError::TrailingSectionText {
            span: Span {
                line: line_num,
                col: close_col + 1 + tail_ws,
            },
            found: tail.trim_end().to_string(),
        });
    }

    Ok(name.to_string())
}

// Parses a double-quoted value supporting ESCAPE SEQUENCES (`\"`, `\\`, `\n`,
// `\t`) in a single left-to-right pass over `char_indices()`.
fn parse_quoted_value(line_num: usize, col_start: usize, text: &str) -> Result<String, ParseError> {
    let mut out = String::new();
    let mut chars = text.char_indices();
    // Consume the opening `'"'`.
    let _ = chars.next();

    let mut col = col_start + 1;
    while let Some((idx, ch)) = chars.next() {
        match ch {
            '"' => {
                let after = &text[idx + 1..];
                let (ws, rest) = skip_leading_ws(after);
                if !rest.is_empty() && !rest.starts_with('#') && !rest.starts_with(';') {
                    return Err(ParseError::TrailingAfterQuote {
                        span: Span {
                            line: line_num,
                            col: col + 1 + ws,
                        },
                        found: rest.trim_end().to_string(),
                    });
                }
                return Ok(out);
            }
            '\\' => {
                let Some((_, esc)) = chars.next() else {
                    return Err(ParseError::UnclosedQuote {
                        span: Span {
                            line: line_num,
                            col: col_start,
                        },
                    });
                };
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    other => {
                        return Err(ParseError::InvalidEscape {
                            span: Span {
                                line: line_num,
                                col,
                            },
                            ch: other,
                        });
                    }
                }
                col += 2;
            }
            other => {
                out.push(other);
                col += 1;
            }
        }
    }

    Err(ParseError::UnclosedQuote {
        span: Span {
            line: line_num,
            col: col_start,
        },
    })
}

fn parse_unquoted_value(text: &str) -> String {
    // Strip an inline `#` or `;` comment if present, then trim trailing spaces.
    let before_comment = match text.find(['#', ';']) {
        Some(idx) => &text[..idx],
        None => text,
    };
    before_comment.trim_end().to_string()
}

/// Parses an INI-style text document into an [`IniDoc`].
///
/// This function is guaranteed never to panic on any UTF-8 input string --
/// Lesson 63 invokes it directly as a property-test and `cargo-fuzz` target.
///
/// # Errors
///
/// Returns a [`ParseError`] carrying 1-based line and column numbers on the
/// first syntax or duplicate-key violation.
pub fn parse_ini(input: &str) -> Result<IniDoc, ParseError> {
    let mut doc = IniDoc::default();
    let mut current_section = String::new();

    for (idx, raw_line) in input.lines().enumerate() {
        let line_num = idx + 1;
        // `str::lines()` already strips both `\n` and `\r\n`, even on Unix.
        let (lead_ws, trimmed) = skip_leading_ws(raw_line);
        let col_start = lead_ws + 1;

        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }

        if trimmed.starts_with('[') {
            current_section = parse_section_line(line_num, col_start, trimmed)?;
            doc.sections.entry(current_section.clone()).or_default();
            continue;
        }

        let Some(eq_idx) = trimmed.find('=') else {
            return Err(ParseError::MissingEquals {
                span: Span {
                    line: line_num,
                    col: col_start,
                },
            });
        };

        let raw_key = &trimmed[..eq_idx];
        let key = raw_key.trim_end();
        if key.is_empty() {
            return Err(ParseError::EmptyKey {
                span: Span {
                    line: line_num,
                    col: col_start,
                },
            });
        }
        if !is_valid_ident(key) {
            return Err(ParseError::InvalidIdentifier {
                span: Span {
                    line: line_num,
                    col: col_start,
                },
                name: key.to_string(),
            });
        }

        let after_eq = &trimmed[eq_idx + 1..];
        let (val_ws, val_start) = skip_leading_ws(after_eq);
        let val_col = col_start + raw_key.chars().count() + 1 + val_ws;

        let value = if val_start.starts_with('"') {
            parse_quoted_value(line_num, val_col, val_start)?
        } else {
            parse_unquoted_value(val_start)
        };

        let table = doc.sections.entry(current_section.clone()).or_default();
        if table.contains_key(key) {
            return Err(ParseError::DuplicateKey {
                span: Span {
                    line: line_num,
                    col: col_start,
                },
                section: if current_section.is_empty() {
                    String::from("(global)")
                } else {
                    current_section
                },
                key: key.to_string(),
            });
        }
        table.insert(key.to_string(), value);
    }

    Ok(doc)
}

// --- LESSON END ---
//
// KEY TAKEAWAYS:
// 1. Track a 1-based SOURCE SPAN (`line`, `col`) as you scan so every error
//    points the user straight at the offending character.
// 2. Process ESCAPE SEQUENCES in one left-to-right pass over `char_indices()`
//    so `\"`, `\\`, `\n`, and `\t` never interfere with one another and byte
//    slicing always stays on valid UTF-8 character boundaries.
// 3. `str::lines()` strips both `\n` and `\r\n` uniformly on all OSes.
// 4. Exposing a pure `parse_ini(&str) -> Result<IniDoc, ParseError>` function
//    makes the parser trivial to unit-test, property-test, and fuzz in Lesson 63.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_ini_with_crlf_comments_and_escapes() -> Result<(), ParseError> {
        let src = concat!(
            "# Top-level key\r\n",
            "mode = production ; inline note\r\n",
            "\r\n",
            "[database]\r\n",
            "host = 127.0.0.1 # local\r\n",
            "port = 5432\r\n",
            "\r\n",
            "[server]\r\n",
            "greeting = \"Hello, \\\"Rust\\\"!\\nPath: C:\\\\bin\\t#ok\" ; comment\r\n",
        );

        let doc = parse_ini(src)?;
        assert_eq!(doc.get("", "mode"), Some("production"));
        assert_eq!(doc.get("database", "host"), Some("127.0.0.1"));
        assert_eq!(doc.get("database", "port"), Some("5432"));
        assert_eq!(
            doc.get("server", "greeting"),
            Some("Hello, \"Rust\"!\nPath: C:\\bin\t#ok")
        );
        Ok(())
    }

    #[test]
    fn tests_every_parse_error_variant_and_message() {
        // 1. UnclosedSection
        let e1 = parse_ini("  [server\n").expect_err("unclosed section");
        assert_eq!(
            e1,
            ParseError::UnclosedSection {
                span: Span { line: 1, col: 3 }
            }
        );
        assert_eq!(
            e1.to_string(),
            "line 1, col 3: unclosed section header (expected ']')"
        );

        // 2. EmptySectionName
        let e2 = parse_ini("[   ]\n").expect_err("empty section");
        assert_eq!(
            e2,
            ParseError::EmptySectionName {
                span: Span { line: 1, col: 5 }
            }
        );
        assert_eq!(
            e2.to_string(),
            "line 1, col 5: section name cannot be empty"
        );

        // 3. TrailingSectionText
        let e3 = parse_ini("[app] junk\n").expect_err("trailing text after ]");
        assert_eq!(
            e3,
            ParseError::TrailingSectionText {
                span: Span { line: 1, col: 7 },
                found: String::from("junk"),
            }
        );
        assert_eq!(
            e3.to_string(),
            "line 1, col 7: unexpected text 'junk' after ']'"
        );

        // 4. MissingEquals
        let e4 = parse_ini("\n  lonely_key\n").expect_err("missing =");
        assert_eq!(
            e4,
            ParseError::MissingEquals {
                span: Span { line: 2, col: 3 }
            }
        );
        assert_eq!(e4.to_string(), "line 2, col 3: expected '=' after key");

        // 5. EmptyKey
        let e5 = parse_ini("= value\n").expect_err("empty key");
        assert_eq!(
            e5,
            ParseError::EmptyKey {
                span: Span { line: 1, col: 1 }
            }
        );
        assert_eq!(e5.to_string(), "line 1, col 1: key name cannot be empty");

        // 6. InvalidIdentifier (both section and key)
        let e6a = parse_ini("[bad name]\n").expect_err("bad section ident");
        assert_eq!(
            e6a,
            ParseError::InvalidIdentifier {
                span: Span { line: 1, col: 2 },
                name: String::from("bad name"),
            }
        );
        assert_eq!(
            e6a.to_string(),
            "line 1, col 2: invalid identifier 'bad name' (use letters, digits, '_', '-', or '.')"
        );

        let e6b = parse_ini("bad key = 1\n").expect_err("bad key ident");
        assert_eq!(
            e6b,
            ParseError::InvalidIdentifier {
                span: Span { line: 1, col: 1 },
                name: String::from("bad key"),
            }
        );

        // 7. DuplicateKey
        let e7 = parse_ini("[app]\nport = 80\nport = 443\n").expect_err("duplicate key");
        assert_eq!(
            e7,
            ParseError::DuplicateKey {
                span: Span { line: 3, col: 1 },
                section: String::from("app"),
                key: String::from("port"),
            }
        );
        assert_eq!(
            e7.to_string(),
            "line 3, col 1: duplicate key 'port' in section 'app'"
        );

        // 8. UnclosedQuote (plain and trailing backslash)
        let e8a = parse_ini("title = \"hello\n").expect_err("unclosed quote");
        assert_eq!(
            e8a,
            ParseError::UnclosedQuote {
                span: Span { line: 1, col: 9 }
            }
        );
        assert_eq!(e8a.to_string(), "line 1, col 9: unclosed quoted string");

        let e8b = parse_ini("title = \"abc\\").expect_err("unclosed trailing backslash");
        assert_eq!(
            e8b,
            ParseError::UnclosedQuote {
                span: Span { line: 1, col: 9 }
            }
        );

        // 9. InvalidEscape
        let e9 = parse_ini("title = \"bad\\q\"\n").expect_err("invalid escape");
        assert_eq!(
            e9,
            ParseError::InvalidEscape {
                span: Span { line: 1, col: 13 },
                ch: 'q',
            }
        );
        assert_eq!(
            e9.to_string(),
            "line 1, col 13: invalid escape sequence '\\q'"
        );

        // 10. TrailingAfterQuote
        let e10 = parse_ini("title = \"ok\" extra\n").expect_err("trailing after quote");
        assert_eq!(
            e10,
            ParseError::TrailingAfterQuote {
                span: Span { line: 1, col: 14 },
                found: String::from("extra"),
            }
        );
        assert_eq!(
            e10.to_string(),
            "line 1, col 14: unexpected characters 'extra' after closing quote"
        );
    }

    #[test]
    fn never_panics_on_tricky_unicode_and_edge_inputs() {
        let edge_cases = [
            "",
            "\r\n\r\n",
            "[\u{1f980}]",
            "key = \"\u{00e9}\\\"",
            "=",
            "[]",
            "\"\"",
            "[a] # ok\nkey = \"caf\u{00e9}\" ; ok",
        ];
        for sample in edge_cases {
            let _ = parse_ini(sample);
        }
    }
}
