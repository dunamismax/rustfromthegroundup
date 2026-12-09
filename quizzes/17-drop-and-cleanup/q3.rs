struct Tag(String);

impl Drop for Tag {
    fn drop(&mut self) {
        print!("[{}]", self.0);
    }
}

fn main() {
    {
        let _keep = Tag(String::from("keep"));
        let temp = Tag(String::from("temp"));
        drop(temp);
        print!(" middle ");
    }
    println!();
}
