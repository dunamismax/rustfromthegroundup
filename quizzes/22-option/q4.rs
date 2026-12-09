fn main() {
    let present: Option<&str> = Some("rust");
    let absent: Option<&str> = None;
    let a = present.map(str::len).unwrap_or(0);
    let b = absent.map(str::len).unwrap_or(0);
    println!("{a} {b}");
}
