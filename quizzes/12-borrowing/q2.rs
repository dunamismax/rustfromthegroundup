fn len_of(s: &str) -> usize {
    s.len()
}

fn main() {
    let word = String::from("Rust");
    let a = len_of(&word);
    let b = len_of(&word);
    println!("{a} {b} {word}");
}
