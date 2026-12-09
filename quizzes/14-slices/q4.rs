fn main() {
    let word = String::from("caf\u{00e9}");
    let bad = &word[..4];
    println!("{bad}");
}
