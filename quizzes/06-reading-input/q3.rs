fn main() {
    let raw = "  42\r\n";
    match raw.trim().parse::<i32>() {
        Ok(n) => println!("ok: {n}"),
        Err(_) => println!("err"),
    }
}
