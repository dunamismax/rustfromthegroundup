// Compile-fail example for Lesson 35: struct field missing a lifetime (`E0106`).
// What is wrong: `Excerpt` holds a borrowed `&str` without declaring a lifetime
// parameter `<'a>`, so Rust cannot track how long the borrowed string must live.
// Fix: declare `struct Excerpt<'a> { text: &'a str }` (or store an owned
// `String` if the struct should own its text).

struct Excerpt {
    text: &str,
}

fn main() {
    let line = String::from("borrowing requires a lifetime");
    let excerpt = Excerpt { text: &line };
    println!("{}", excerpt.text);
}
