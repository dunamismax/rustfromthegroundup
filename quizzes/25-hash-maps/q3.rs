use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    let team = String::from("gold");
    scores.insert(team, 5);
    println!("{team}: {:?}", scores.get("gold"));
}
