trait Name {
    fn name(&self) -> &str;
}

struct A;
struct B;

impl Name for A {
    fn name(&self) -> &str {
        "A"
    }
}

impl Name for B {
    fn name(&self) -> &str {
        "B"
    }
}

fn pair<T: Name>(first: &T, second: &T) {
    println!("{} and {}", first.name(), second.name());
}

fn main() {
    pair(&A, &B);
}
