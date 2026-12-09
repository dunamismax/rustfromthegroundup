fn take(s: String) {
    println!("{}", s.len());
}

fn main() {
    let word = String::from("hello");
    take(word);
    println!("{word}");
}
