// Lesson 23 deliberate compiler error (E0277): using `?` inside a function
// whose return type is `()` instead of `Result` or `Option`.
//
// Fix: change `fn main()` to `fn main() -> Result<(), String>` and return
// `Ok(())` at the end (or handle the `Result` with `match`).

fn parse_port(text: &str) -> Result<u16, String> {
    text.trim()
        .parse::<u16>()
        .map_err(|err| format!("invalid port '{text}': {err}"))
}

fn main() {
    let port = parse_port("8080")?;
    println!("Listening on port {port}");
}
