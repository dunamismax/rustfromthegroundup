fn main() {
    let a = matches!(Some(12), Some(n) if n > 10);
    let b = matches!(Some(4), Some(n) if n > 10);
    println!("{a} {b}");
}
