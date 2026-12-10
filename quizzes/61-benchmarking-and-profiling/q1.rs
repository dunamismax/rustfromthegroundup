use std::hint::black_box;

fn main() {
    let n = black_box(100_u64);
    let sum: u64 = black_box((0..n).sum());
    println!("sum = {sum}");
}
