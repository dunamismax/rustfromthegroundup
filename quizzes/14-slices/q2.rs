fn main() {
    let word = String::from("rustlang");
    let left = &word[..4];
    let right = &word[4..];
    println!("{left} {right}");
}
