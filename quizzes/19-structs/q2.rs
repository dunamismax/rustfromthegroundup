struct Counter {
    value: u32,
}

fn main() {
    let counter = Counter { value: 0 };
    counter.value = 5;
    println!("{}", counter.value);
}
