struct Tag {
    name: String,
}

impl Tag {
    fn into_name(self) -> String {
        self.name
    }
}

fn main() {
    let tag = Tag {
        name: String::from("A"),
    };
    let extracted = tag.into_name();
    println!("{} and {}", extracted, tag.name);
}
