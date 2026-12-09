use std::collections::HashMap;

fn main() {
    let mut book = HashMap::new();
    book.insert("ada", "555-0101");
    let first = book.remove("ada");
    let second = book.remove("ada");
    println!("{first:?} {second:?}");
}
