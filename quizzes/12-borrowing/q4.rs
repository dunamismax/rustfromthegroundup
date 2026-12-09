fn byte_count(s: &str) -> usize {
    s.len()
}

fn main() {
    let owned = String::from("hello");
    println!("{} {}", byte_count(&owned), byte_count("rust"));
}
