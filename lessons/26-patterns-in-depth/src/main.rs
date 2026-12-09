//! # Lesson 26: Patterns in Depth
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Destructuring structs and enums, nested patterns, match guards (`if`),
//! `@` bindings for testing and capturing a value at once, and the `matches!`
//! macro.
//!
//! Run it with: `cargo run -p l26-patterns-in-depth`

// --- LESSON START ---

#[derive(Debug)]
struct Endpoint {
    host: String,
    port: u16,
}

#[derive(Debug)]
enum Payload {
    Ping,
    StatusCode(u16),
    Transfer { from: Endpoint, bytes: usize },
}

// --- Part 1: Destructuring Structs, Nested Patterns, Guards, and `@` ---
//
// Patterns can unpack structs, tuples, and enums several layers deep in a
// single arm -- a NESTED PATTERN:
//
//   Payload::Transfer { from: Endpoint { host, port: 443 }, bytes }
//
// Notice three powerful tools working together below:
// 1. AT-BINDING (`code @ 200..=299`): tests whether the value falls inside the
//    inclusive range `200..=299` AND binds that exact number to `code` at the
//    same time.
// 2. MATCH GUARD (`if *bytes >= 1_000_000`): adds an extra boolean check to an
//    arm. Because the compiler does not evaluate arbitrary `if` conditions for
//    exhaustiveness, keep a non-guarded arm below it to cover remaining values.
// 3. `..` inside a struct pattern ignores any fields you do not need.
fn describe_payload(payload: &Payload) -> String {
    match payload {
        Payload::Ping => String::from("Ping -> heartbeat"),
        Payload::StatusCode(code @ 200..=299) => format!("Status {code} -> success ({code})"),
        Payload::StatusCode(code @ 400..=499) => format!("Status {code} -> client error ({code})"),
        Payload::StatusCode(code @ 500..=599) => format!("Status {code} -> server error ({code})"),
        Payload::StatusCode(other) => format!("Status {other} -> other ({other})"),
        Payload::Transfer {
            from: Endpoint { host, port: 443 },
            bytes,
        } if *bytes >= 1_000_000 => {
            format!("Secure large transfer from {host}: {bytes} bytes")
        }
        Payload::Transfer {
            from: Endpoint { host, port: 443 },
            bytes,
        } => {
            format!("Secure transfer from {host}: {bytes} bytes")
        }
        Payload::Transfer {
            from: Endpoint { host, port },
            bytes,
        } => {
            format!("Transfer from {host}:{port}: {bytes} bytes")
        }
    }
}

// --- Part 2: The `matches!` Macro ---
//
// Whenever a `match` exists only to return `true` or `false`, the standard
// library's `matches!(value, pattern)` macro expresses the exact same test in
// one readable line -- including `|`, ranges, nested patterns, and `if` guards!
fn is_ok_or_ping(payload: &Payload) -> bool {
    matches!(payload, Payload::Ping | Payload::StatusCode(200..=299))
}

fn is_secure_transfer(payload: &Payload) -> bool {
    matches!(
        payload,
        Payload::Transfer {
            from: Endpoint { port: 443, .. },
            ..
        }
    )
}

fn main() {
    // 1. Destructuring a struct directly in a `let` statement.
    let api = Endpoint {
        host: String::from("api.example.com"),
        port: 443,
    };
    let Endpoint { host, port } = &api;
    println!("Destructured host={host}, port={port}");

    // 2. Pattern matching with `@` bindings, nested struct patterns, guards,
    //    and `matches!`.
    let events = [
        Payload::Ping,
        Payload::StatusCode(201),
        Payload::StatusCode(404),
        Payload::StatusCode(503),
        Payload::Transfer {
            from: api,
            bytes: 2_048_000,
        },
        Payload::Transfer {
            from: Endpoint {
                host: String::from("local.dev"),
                port: 8080,
            },
            bytes: 512,
        },
    ];

    for event in &events {
        println!(
            "{} | ok_or_ping={} | secure_transfer={}",
            describe_payload(event),
            is_ok_or_ping(event),
            is_secure_transfer(event)
        );
    }
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Structs and enums can be destructured in `let` bindings and `match` arms,
//   nesting patterns as deeply as your data requires, with `..` ignoring fields.
// - `@` bindings (`code @ 200..=299`) test a pattern and bind the matched value
//   at the same time.
// - Match guards (`pattern if condition`) refine an arm with arbitrary boolean
//   logic, while leaving exhaustiveness to the non-guarded arms.
// - Use `matches!(value, pattern)` when you only need a `bool` result.

// Automated tests (`cargo test -p l26-patterns-in-depth`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{Endpoint, Payload, describe_payload, is_ok_or_ping, is_secure_transfer};

    #[test]
    fn status_codes_use_at_bindings_and_fallback() {
        assert_eq!(
            describe_payload(&Payload::StatusCode(200)),
            "Status 200 -> success (200)"
        );
        assert_eq!(
            describe_payload(&Payload::StatusCode(418)),
            "Status 418 -> client error (418)"
        );
        assert_eq!(
            describe_payload(&Payload::StatusCode(500)),
            "Status 500 -> server error (500)"
        );
        assert_eq!(
            describe_payload(&Payload::StatusCode(302)),
            "Status 302 -> other (302)"
        );
    }

    #[test]
    fn nested_patterns_and_guards_distinguish_transfers() {
        let small_tls = Payload::Transfer {
            from: Endpoint {
                host: String::from("cdn.test"),
                port: 443,
            },
            bytes: 100,
        };
        let big_tls = Payload::Transfer {
            from: Endpoint {
                host: String::from("cdn.test"),
                port: 443,
            },
            bytes: 1_500_000,
        };
        let plain = Payload::Transfer {
            from: Endpoint {
                host: String::from("cdn.test"),
                port: 80,
            },
            bytes: 1_500_000,
        };

        assert_eq!(
            describe_payload(&small_tls),
            "Secure transfer from cdn.test: 100 bytes"
        );
        assert_eq!(
            describe_payload(&big_tls),
            "Secure large transfer from cdn.test: 1500000 bytes"
        );
        assert_eq!(
            describe_payload(&plain),
            "Transfer from cdn.test:80: 1500000 bytes"
        );
    }

    #[test]
    fn matches_macro_helpers_classify_correctly() {
        assert!(is_ok_or_ping(&Payload::Ping));
        assert!(is_ok_or_ping(&Payload::StatusCode(204)));
        assert!(!is_ok_or_ping(&Payload::StatusCode(404)));

        let tls = Payload::Transfer {
            from: Endpoint {
                host: String::from("app.test"),
                port: 443,
            },
            bytes: 10,
        };
        let plain = Payload::Transfer {
            from: Endpoint {
                host: String::from("app.test"),
                port: 80,
            },
            bytes: 10,
        };
        assert!(is_secure_transfer(&tls));
        assert!(!is_secure_transfer(&plain));
        assert!(!is_secure_transfer(&Payload::Ping));
    }
}
