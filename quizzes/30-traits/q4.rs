trait Status {
    fn label(&self) -> &str;
}

struct Ready;

impl Status for Ready {
    fn label(&self) -> &str {
        "ready"
    }
}

fn make_status() -> impl Status {
    Ready
}

fn main() {
    let s = make_status();
    println!("{}", s.label());
}
