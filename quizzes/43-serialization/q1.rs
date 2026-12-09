use std::collections::BTreeMap;

fn main() {
    let mut map = BTreeMap::new();
    map.insert("c", 3);
    map.insert("a", 1);
    map.insert("b", 2);
    let keys: Vec<&str> = map.keys().copied().collect();
    println!("{}", keys.join(","));
}
