struct Tag {
    name: &str,
}

fn main() {
    let t = Tag { name: "rust" };
    println!("{}", t.name);
}
