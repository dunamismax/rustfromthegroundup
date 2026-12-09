use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert("a", 10);
    let a = *map.entry("a").or_insert(50);
    let b = *map.entry("b").or_insert(99);
    println!("{a} {b}");
}
