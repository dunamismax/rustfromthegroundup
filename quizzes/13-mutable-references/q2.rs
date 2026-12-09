fn main() {
    let mut word = String::from("Rust");
    let reader = &word;
    let writer = &mut word;
    writer.push('!');
    println!("{reader}");
}
