fn main() {
    let raw = "42\n";
    match raw.parse::<i32>() {
        Ok(n) => println!("ok: {n}"),
        Err(_) => println!("err"),
    }
}
