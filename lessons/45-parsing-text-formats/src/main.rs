//! Binary entry point for Lesson 45: Parsing Text Formats.
//!
//! Run the built-in demo: `cargo run -p l45-parsing-text-formats`
//! Parse a file on disk:  `cargo run -p l45-parsing-text-formats -- lessons/45-parsing-text-formats/samples/server.ini`

use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use l45_parsing_text_formats::parse_ini;

const DEMO_INI: &str = r#"# Built-in sample INI
[database]
host = 127.0.0.1
port = 5432

[server]
greeting = "Hello, \"Rust\"!"
"#;

fn main() -> ExitCode {
    let source = match env::args().nth(1) {
        Some(path_arg) => {
            let path = Path::new(&path_arg);
            match fs::read_to_string(path) {
                Ok(text) => text,
                Err(err) => {
                    eprintln!("error: failed to read '{}': {err}", path.display());
                    return ExitCode::FAILURE;
                }
            }
        }
        None => DEMO_INI.to_string(),
    };

    match parse_ini(&source) {
        Ok(doc) => {
            for (section, entries) in &doc.sections {
                if section.is_empty() {
                    println!("(global)");
                } else {
                    println!("[{section}]");
                }
                for (key, value) in entries {
                    println!("  {key} = {value}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("parse error: {err}");
            ExitCode::FAILURE
        }
    }
}
