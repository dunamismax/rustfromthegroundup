use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert("a", 10);
    let old = map.insert("a", 25);
    println!("{old:?} {:?}", map.get("a"));
}
