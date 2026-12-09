trait Label {
    fn name(&self) -> &str;

    fn tag(&self) -> String {
        format!("default:{}", self.name())
    }
}

struct Alpha;
struct Beta;

impl Label for Alpha {
    fn name(&self) -> &str {
        "a"
    }
}

impl Label for Beta {
    fn name(&self) -> &str {
        "b"
    }

    fn tag(&self) -> String {
        format!("custom:{}", self.name())
    }
}

fn main() {
    println!("{} | {}", Alpha.tag(), Beta.tag());
}
