fn main() {
    let words = vec![String::from("a"), String::from("b")];
    let mut iter = words.into_iter();
    if let Some(first) = iter.next() {
        println!("{first} {}", words.len());
    }
}
