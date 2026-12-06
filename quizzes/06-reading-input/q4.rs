use std::io::BufRead;

fn main() {
    let mut input = "".as_bytes();
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(0) => println!("eof"),
        Ok(n) => println!("read {n}"),
        Err(_) => println!("io error"),
    }
}
