use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct Negative;

impl fmt::Display for Negative {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "negative value")
    }
}

impl Error for Negative {}

fn parse_non_negative(s: &str) -> Result<i32, Box<dyn Error>> {
    let n: i32 = s.parse()?;
    if n < 0 {
        return Err(Box::new(Negative));
    }
    Ok(n)
}

fn main() {
    if let Err(err) = parse_non_negative("-5") {
        println!("{err}");
    }
}
