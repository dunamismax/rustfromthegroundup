struct Tag(String);

impl Drop for Tag {
    fn drop(&mut self) {
        print!("[{}]", self.0);
    }
}

fn main() {
    {
        let _a = Tag(String::from("A"));
        let _b = Tag(String::from("B"));
    }
    println!();
}
