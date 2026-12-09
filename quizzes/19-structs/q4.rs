struct Badge {
    owner: String,
    level: u32,
}

fn main() {
    let first = Badge {
        owner: String::from("Ada"),
        level: 1,
    };
    let second = Badge { level: 2, ..first };
    println!("{} and {}", first.owner, second.owner);
}
