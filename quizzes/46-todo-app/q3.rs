#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Priority {
    Low,
    Normal,
    High,
}

fn main() {
    let mut items = vec![Priority::Normal, Priority::Low, Priority::High];
    items.sort_by(|a, b| b.cmp(a));
    println!("{items:?}");
}
