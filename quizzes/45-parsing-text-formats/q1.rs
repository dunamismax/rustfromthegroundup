fn main() {
    let lines: Vec<&str> = "a\r\nb\r\n".lines().collect();
    println!("{lines:?}");
}
