// Deliberate compile error E0004: non-exhaustive `match` missing one enum
// variant (`Priority::High`).
// Fix: add a `Priority::High => ...` arm (or a `_ => ...` catch-all arm).

enum Priority {
    Low,
    Medium,
    High,
}

fn label(p: &Priority) -> &str {
    match p {
        Priority::Low => "low",
        Priority::Medium => "medium",
    }
}

fn main() {
    let p = Priority::High;
    println!("{}", label(&p));
}
