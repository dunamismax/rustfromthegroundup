fn main() {
    let total = [1, 2, 3].iter().fold(10, |acc, &x| acc + x);
    println!("{total}");
}
