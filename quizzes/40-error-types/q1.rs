use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct MyError(ParseIntError);

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad number")
    }
}

impl Error for MyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

fn main() {
    let inner = "oops".parse::<i32>().expect_err("invalid int");
    let err = MyError(inner);
    let mut depth = 1;
    let mut cur = err.source();
    while let Some(next) = cur {
        depth += 1;
        cur = next.source();
    }
    println!("depth = {depth}");
}
