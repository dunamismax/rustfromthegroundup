use std::collections::BTreeMap;

fn main() {
    let ops = [
        ("SET", "lang", "rust"),
        ("SET", "tmp", "draft"),
        ("SET", "lang", "rust 2024"),
        ("DEL", "tmp", ""),
    ];
    let mut index = BTreeMap::new();
    for (op, k, v) in ops {
        match op {
            "SET" => {
                index.insert(k, v);
            }
            "DEL" => {
                index.remove(k);
            }
            _ => {}
        }
    }
    println!("live = {}, lang = {:?}", index.len(), index.get("lang"));
}
