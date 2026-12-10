//! # Lesson 63: Fuzzing and Property Tests
//!
//! Part 8: The Toolsmith Path. First published 2026-12-10.
//!
//! Example-based unit tests only check the inputs you thought to write down.
//! Property-based testing (`proptest` on stable Rust) generates hundreds of
//! random structured inputs and automatically shrinks failures to a minimal
//! counterexample, while coverage-guided fuzzing (`cargo-fuzz` + `libFuzzer`
//! on nightly) mutates raw byte streams to hunt for panics and broken
//! invariants in Lesson 45's INI parser.
//!
//! Run the demo:       `cargo run -p l63-fuzzing-and-property-tests`
//! Run property tests: `cargo test -p l63-fuzzing-and-property-tests`
//! Run the fuzz target (Linux/macOS, pinned nightly):
//!   `cargo xtask fuzz parse_ini`

// --- LESSON START ---

use std::fmt::Write as _;

use l45_parsing_text_formats::{IniDoc, ParseError, Span, parse_ini};

// =========================================================================
// 1. Writing a round-trip encoder for PROPERTY-BASED TESTING
// =========================================================================
//
// In PROPERTY-BASED TESTING you state an invariant that must hold for *every*
// valid input rather than checking three hand-picked examples. One of the
// strongest properties for any parser is a ROUND-TRIP PROPERTY:
//
//   parse_ini(&format_ini(&doc)) == Ok(doc)
//
// If `format_ini` escapes special characters accurately and `parse_ini` decodes
// them symmetrically, every generated `IniDoc` must survive a format -> parse
// round trip identically.

/// Escapes characters that have special meaning inside a double-quoted INI
/// value (`\\`, `\"`, `\n`, `\t`).
#[must_use]
pub fn escape_ini_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

/// Serializes an [`IniDoc`] into canonical INI text with every value quoted.
///
/// Top-level keys (stored under section `""`) are emitted first because
/// `BTreeMap` orders `""` before every non-empty section name.
#[must_use]
pub fn format_ini(doc: &IniDoc) -> String {
    let mut out = String::new();
    for (section, entries) in &doc.sections {
        if !section.is_empty() {
            let _ = writeln!(out, "[{section}]");
        }
        for (key, value) in entries {
            let escaped = escape_ini_value(value);
            let _ = writeln!(out, "{key} = \"{escaped}\"");
        }
    }
    out
}

/// Extracts the 1-based [`Span`] from any [`ParseError`] variant so property
/// tests can check that every error points at a valid `line >= 1, col >= 1`.
#[must_use]
pub fn error_span(err: &ParseError) -> Span {
    match err {
        ParseError::UnclosedSection { span }
        | ParseError::EmptySectionName { span }
        | ParseError::TrailingSectionText { span, .. }
        | ParseError::MissingEquals { span }
        | ParseError::EmptyKey { span }
        | ParseError::InvalidIdentifier { span, .. }
        | ParseError::DuplicateKey { span, .. }
        | ParseError::UnclosedQuote { span }
        | ParseError::InvalidEscape { span, .. }
        | ParseError::TrailingAfterQuote { span, .. } => *span,
    }
}

// =========================================================================
// 2. Shared FUZZ TARGET entry point (`cargo-fuzz` + regression tests)
// =========================================================================
//
// Coverage-guided FUZZING (`cargo-fuzz`, backed by LLVM's `libFuzzer`) feeds
// arbitrary byte slices `&[u8]` into a FUZZ TARGET while instrumenting every
// branch in your code. Whenever a mutation discovers a new branch, the fuzzer
// saves it into its SEED CORPUS and mutates it further.
//
// Putting the target logic in a normal library function lets BOTH
// `fuzz/fuzz_targets/parse_ini.rs` and our deterministic regression tests call
// the exact same code!

/// Exercises Lesson 45's `parse_ini` against arbitrary untrusted bytes:
///
/// 1. Non-UTF-8 inputs are ignored cleanly (the parser accepts `&str`).
/// 2. `parse_ini(text)` must NEVER panic on any UTF-8 input.
/// 3. If `parse_ini(text)` returns `Ok(doc)`, formatting and re-parsing `doc`
///    must round-trip to the exact same `IniDoc`.
/// 4. If `parse_ini(text)` returns `Err(err)`, its error span must be 1-based.
///
/// # Panics
///
/// Panics if any parser invariant above is violated -- which causes `libFuzzer`
/// or `cargo test` to report the minimal failing input immediately.
pub fn fuzz_parse_ini_bytes(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };

    match parse_ini(text) {
        Ok(doc) => {
            let rendered = format_ini(&doc);
            let reparsed = parse_ini(&rendered).expect("formatted IniDoc must parse back cleanly");
            assert_eq!(
                reparsed, doc,
                "round-trip mismatch for input:\n{text:?}\nrendered:\n{rendered:?}"
            );
        }
        Err(err) => {
            let span = error_span(&err);
            assert!(
                span.line >= 1 && span.col >= 1,
                "invalid 0-based span {span:?} for input {text:?}"
            );
        }
    }
}

// =========================================================================
// 3. Turning tricky and discovered inputs into permanent regression tests
// =========================================================================
//
// Whenever `proptest` (after SHRINKING a failing input) or `cargo-fuzz` finds
// a crash or edge case, save that exact byte sequence here so `cargo test`
// replays it forever on Linux, macOS, and Windows.

/// Curated edge-case and fuzz-style byte sequences replayed on every test run.
pub const REGRESSION_INPUTS: &[&[u8]] = &[
    b"",
    b"\xff\xfe\xfd",
    b"[section]\nkey = \"unclosed\\",
    b"[app]\r\nkey = \"line1\\nline2\\t\\\\\\\"ok\\\"\" ; comment\r\n",
    b"[\xf0\x9f\xa6\x80]\nkey = value\n",
    b"[a]\n[b]\nkey = \"#not_a_comment;still_value\"\n",
    b"top = 1\n[sec]\nempty_val =\n",
    b"k = \"bare\rcarriage\"\n",
];

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. Put `proptest` in `[dev-dependencies]` so property-based tests run on
//    stable Rust with `cargo test` without adding dependencies to release
//    binaries.
// 2. State strong algebraic invariants -- "never panics on any input",
//    "round-trip `parse(format(x)) == Ok(x)`", and "error spans are 1-based" --
//    and let SHRINKING isolate the smallest failing case automatically.
// 3. Use coverage-guided FUZZING (`cargo-fuzz` on pinned nightly) on every
//    parser that handles untrusted input, sharing the entry point between
//    `fuzz/fuzz_targets/*.rs` and your unit tests.
// 4. Every crash or edge case a fuzzer ever uncovers becomes a permanent
//    regression test in `cargo test`.

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;

    use proptest::prelude::*;

    use super::*;

    fn valid_ident() -> impl Strategy<Value = String> {
        "[a-zA-Z0-9_.-]{1,12}"
    }

    fn arbitrary_ini_value() -> impl Strategy<Value = String> {
        // Cover ASCII punctuation (`"`, `\`, `#`, `;`, `=`, `[`, `]`), spaces,
        // tabs, newlines, and non-ASCII Unicode scalar values.
        "[a-zA-Z0-9 _\\t\\n\"\\\\#;=\\[\\]\u{00e9}\u{1f980}]{0,24}"
    }

    fn arbitrary_ini_doc() -> impl Strategy<Value = IniDoc> {
        let top_level = prop::collection::btree_map(valid_ident(), arbitrary_ini_value(), 0..4);
        let named_sections = prop::collection::btree_map(
            valid_ident(),
            prop::collection::btree_map(valid_ident(), arbitrary_ini_value(), 0..4),
            0..4,
        );

        (top_level, named_sections).prop_map(|(top, mut sections)| {
            if !top.is_empty() {
                sections.insert(String::new(), top);
            }
            IniDoc { sections }
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]

        #[test]
        fn parse_ini_never_panics_on_arbitrary_utf8(input in ".*") {
            let _ = parse_ini(&input);
        }

        #[test]
        fn valid_ini_doc_round_trips_through_format_and_parse(doc in arbitrary_ini_doc()) {
            let text = format_ini(&doc);
            let parsed = parse_ini(&text);
            prop_assert_eq!(parsed, Ok(doc));
        }

        #[test]
        fn parse_error_spans_are_always_one_based(input in ".*") {
            if let Err(err) = parse_ini(&input) {
                let span = error_span(&err);
                prop_assert!(span.line >= 1);
                prop_assert!(span.col >= 1);
            }
        }
    }

    #[test]
    fn regression_inputs_and_seed_corpus_never_panic() {
        for sample in REGRESSION_INPUTS {
            fuzz_parse_ini_bytes(sample);
        }

        let corpus_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/parse_ini");
        let entries: Vec<PathBuf> = fs::read_dir(&corpus_dir)
            .expect("seed corpus directory should exist")
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        assert!(
            !entries.is_empty(),
            "seed corpus should contain at least one file"
        );
        for seed in entries {
            let bytes = fs::read(&seed).expect("read seed corpus file");
            fuzz_parse_ini_bytes(&bytes);
        }
    }

    #[test]
    fn format_ini_preserves_top_level_and_empty_sections() {
        let mut doc = IniDoc::default();
        doc.sections.insert(
            String::new(),
            BTreeMap::from([(String::from("mode"), String::from("dev"))]),
        );
        doc.sections.insert(String::from("empty"), BTreeMap::new());
        doc.sections.insert(
            String::from("db"),
            BTreeMap::from([(String::from("note"), String::from("a\"b\\c\nd\te"))]),
        );

        let rendered = format_ini(&doc);
        assert_eq!(parse_ini(&rendered), Ok(doc));
    }
}
