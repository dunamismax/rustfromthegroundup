fn main() {
    let missing: Option<i32> = None;
    let value = missing.unwrap();
    println!("{value}");
}
