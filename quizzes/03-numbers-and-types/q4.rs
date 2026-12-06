fn add_one(x: u8) -> u8 {
    x + 1
}

fn main() {
    let sum = add_one(255);
    println!("{sum}");
}
