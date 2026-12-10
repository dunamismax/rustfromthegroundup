//! Binary entry point for Lesson 63: runs a sample INI round-trip and replays
//! all regression inputs so `cargo run -p l63-fuzzing-and-property-tests`
//! demonstrates both property testing and fuzz-target invariants.

use std::collections::BTreeMap;

use l45_parsing_text_formats::{IniDoc, parse_ini};
use l63_fuzzing_and_property_tests::{REGRESSION_INPUTS, format_ini, fuzz_parse_ini_bytes};

fn main() {
    let mut doc = IniDoc::default();
    doc.sections.insert(
        String::new(),
        BTreeMap::from([(String::from("env"), String::from("staging"))]),
    );
    doc.sections.insert(
        String::from("server"),
        BTreeMap::from([
            (String::from("host"), String::from("127.0.0.1")),
            (
                String::from("banner"),
                String::from("Hello \"Rust\"!\nTab:\t#safe"),
            ),
        ]),
    );

    let rendered = format_ini(&doc);
    let reparsed = parse_ini(&rendered).expect("sample INI round-trip must succeed");
    assert_eq!(reparsed, doc);
    println!(
        "Formatted INI round-trip OK: {} section(s)",
        reparsed.sections.len()
    );

    for sample in REGRESSION_INPUTS {
        fuzz_parse_ini_bytes(sample);
    }
    println!(
        "Replayed {} regression input(s) with 0 panics",
        REGRESSION_INPUTS.len()
    );
    println!("Run property tests: cargo test -p l63-fuzzing-and-property-tests");
    println!("Run libFuzzer:      cargo xtask fuzz parse_ini");
}
