struct Counter {
    value: u32,
}

impl Counter {
    fn bump(&mut self) {
        self.value += 1;
    }
}

fn main() {
    let c = Counter { value: 0 };
    c.bump();
    println!("{}", c.value);
}
