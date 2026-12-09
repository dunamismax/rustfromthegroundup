struct Tagged<T> {
    value: T,
}

impl Tagged<i32> {
    fn is_positive(&self) -> bool {
        self.value > 0
    }
}

fn main() {
    let item = Tagged { value: "rust" };
    println!("{}", item.is_positive());
}
