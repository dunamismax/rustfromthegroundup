fn main() {
    let mut word = String::from("Rust");
    let reader = &word;
    let n = reader.len();
    let writer = &mut word;
    writer.push('!');
    println!("{n} {word}");
}
