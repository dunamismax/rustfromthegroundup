//! # Lesson 21: Enums and `match`
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Modeling values that can be one of several shapes using enums with data,
//! branching safely with exhaustive `match` expressions, using `_` as a
//! wildcard catch-all, and why a missing variant fails with `E0004`.
//!
//! Run it with: `cargo run -p l21-enums-and-match`

// --- LESSON START ---

// --- Part 1: Simple Enums ---
//
// A struct holds ALL of its fields at the same time (an AND type: title AND
// author AND pages). An ENUM ("enumeration") holds EXACTLY ONE choice out of
// a fixed list of possibilities (an OR type).
//
// Each possibility inside an enum is called a VARIANT.
#[derive(Debug)]
enum Priority {
    Low,
    Medium,
    High,
}

// `match` inspects an enum and runs the arm whose pattern fits.
// Just like `if` (Lesson 5), `match` is an expression whose arms must all
// evaluate to the same type.
//
// Every `match` in Rust enforces EXHAUSTIVENESS: the compiler checks that you
// handled EVERY variant. Forget even one variant and compilation fails with
// `E0004`.
fn response_window(priority: &Priority) -> &str {
    match priority {
        Priority::Low => "48h",
        Priority::Medium => "8h",
        Priority::High => "1h",
    }
}

// --- Part 2: The Wildcard Pattern (`_`) ---
//
// When you only care about one or two variants and want a fallback for all
// others, use the WILDCARD PATTERN `_` as the final arm. `_` matches any
// remaining value without binding it to a variable.
//
// Tip: naming every variant explicitly is often safer than `_`, because if
// you add a new variant later, the compiler will point out every `match` that
// needs updating.
fn priority_badge(priority: &Priority) -> &str {
    match priority {
        Priority::High => "URGENT",
        _ => "normal",
    }
}

// --- Part 3: Enums Carrying Data ---
//
// Unlike enums in many languages (which are just integers), EVERY Rust enum
// variant can carry its own data of any shape:
// - unit-like (no data):          `Play`, `Pause`
// - tuple-like (unnamed fields):  `Volume(u8)`
// - struct-like (named fields):   `Load { title: String, seconds: u32 }`
//
// Enums can have `impl` blocks and methods just like structs!
#[derive(Debug)]
enum PlayerCommand {
    Load { title: String, seconds: u32 },
    Play,
    Pause,
    Volume(u8),
}

impl PlayerCommand {
    // Matching on `&self` borrows the data inside each variant (`title`,
    // `seconds`, `level`) without moving the `String` out of `self`.
    fn describe(&self) -> String {
        match self {
            Self::Load { title, seconds } => format!("Load '{title}' ({seconds}s)"),
            Self::Play => String::from("Play"),
            Self::Pause => String::from("Pause"),
            Self::Volume(level) => format!("Set volume to {level}%"),
        }
    }

    // You can combine multiple patterns in one arm with `|` ("or").
    fn command_group(&self) -> &str {
        match self {
            Self::Play | Self::Pause => "transport",
            Self::Load { .. } | Self::Volume(_) => "media",
        }
    }
}

fn main() {
    let priorities = [Priority::High, Priority::Medium, Priority::Low];
    for p in &priorities {
        println!(
            "Priority {p:?} -> badge: {} (response: {})",
            priority_badge(p),
            response_window(p)
        );
    }

    let commands = [
        PlayerCommand::Load {
            title: String::from("Rust Radio"),
            seconds: 185,
        },
        PlayerCommand::Play,
        PlayerCommand::Volume(75),
        PlayerCommand::Pause,
    ];

    for cmd in &commands {
        println!("{} | group: {}", cmd.describe(), cmd.command_group());
    }
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - An `enum` represents a value that is always exactly one of its variants.
// - Variants can carry no data (`Play`), tuple data (`Volume(u8)`), or named
//   struct-like fields (`Load { title: String, seconds: u32 }`).
// - `match` is checked for exhaustiveness at compile time: missing any variant
//   fails with `E0004`.
// - Use `_` as a wildcard catch-all arm when several variants share a fallback,
//   or list variants explicitly so the compiler flags every `match` when a new
//   variant is added.

// Automated tests (`cargo test -p l21-enums-and-match`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{PlayerCommand, Priority, priority_badge, response_window};

    #[test]
    fn priority_helpers_handle_every_variant() {
        assert_eq!(response_window(&Priority::Low), "48h");
        assert_eq!(response_window(&Priority::Medium), "8h");
        assert_eq!(response_window(&Priority::High), "1h");

        assert_eq!(priority_badge(&Priority::Low), "normal");
        assert_eq!(priority_badge(&Priority::Medium), "normal");
        assert_eq!(priority_badge(&Priority::High), "URGENT");
    }

    #[test]
    fn player_command_describes_all_variant_shapes() {
        let load = PlayerCommand::Load {
            title: String::from("Intro"),
            seconds: 42,
        };
        assert_eq!(load.describe(), "Load 'Intro' (42s)");
        assert_eq!(PlayerCommand::Play.describe(), "Play");
        assert_eq!(PlayerCommand::Pause.describe(), "Pause");
        assert_eq!(PlayerCommand::Volume(50).describe(), "Set volume to 50%");
    }

    #[test]
    fn command_group_classifies_every_variant() {
        assert_eq!(PlayerCommand::Play.command_group(), "transport");
        assert_eq!(PlayerCommand::Pause.command_group(), "transport");
        assert_eq!(PlayerCommand::Volume(10).command_group(), "media");
        let load = PlayerCommand::Load {
            title: String::from("Track"),
            seconds: 10,
        };
        assert_eq!(load.command_group(), "media");
    }
}
