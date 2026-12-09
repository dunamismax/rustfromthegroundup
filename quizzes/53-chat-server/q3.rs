use std::collections::BTreeMap;

fn main() {
    let mut users = BTreeMap::new();
    users.insert(1_u64, "cara");
    users.insert(2_u64, "ada");
    users.insert(3_u64, "bob");
    let mut names: Vec<&str> = users.values().copied().collect();
    names.sort_unstable();
    println!("online: {}", names.join(", "));
}
