use std::num::ParseIntError;

#[derive(Debug)]
enum AppErr {
    BadInt(ParseIntError),
}

fn parse_port(s: &str) -> Result<u16, AppErr> {
    let n = s.parse::<u16>()?;
    Ok(n)
}

fn main() {
    println!("{:?}", parse_port("abc"));
}
