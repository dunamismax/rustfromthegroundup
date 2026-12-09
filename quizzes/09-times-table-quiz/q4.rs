use std::io::BufRead;

fn read_once(reader: &mut impl BufRead) -> (bool, u32) {
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(0) | Err(_) => (false, 0),
        Ok(_) => match line.trim().parse::<u32>() {
            Ok(n) => (true, n),
            Err(_) => (false, 0),
        },
    }
}

fn main() {
    let mut input = "".as_bytes();
    let (ok, value) = read_once(&mut input);
    if ok {
        println!("got {value}");
    } else {
        println!("stopped early");
    }
}
