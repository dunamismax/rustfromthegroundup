fn main() {
    let mut word = String::from("Rust");
    let a = &mut word;
    let b = &mut word;
    a.push('!');
    b.push('!');
    println!("{word}");
}
