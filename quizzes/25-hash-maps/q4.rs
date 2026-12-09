use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in "cat dog cat".split_whitespace() {
        let c = counts.entry(word).or_insert(0);
        *c += 1;
    }
    println!(
        "cat={} dog={}",
        counts.get("cat").copied().unwrap_or(0),
        counts.get("dog").copied().unwrap_or(0)
    );
}
