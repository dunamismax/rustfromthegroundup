use std::num::ParseIntError;

#[derive(Debug)]
enum AppErr {
    BadInt(ParseIntError),
}

impl From<ParseIntError> for AppErr {
    fn from(err: ParseIntError) -> Self {
        Self::BadInt(err)
    }
}

fn parse_port(s: &str) -> Result<u16, AppErr> {
    let n: u16 = s.parse()?;
    Ok(n)
}

fn main() {
    match parse_port("abc") {
        Ok(n) => println!("{n}"),
        Err(AppErr::BadInt(_)) => println!("converted via From"),
    }
}
