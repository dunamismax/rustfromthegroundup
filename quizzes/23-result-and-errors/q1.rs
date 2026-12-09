fn parse_positive(text: &str) -> Result<i32, &str> {
    match text.parse::<i32>() {
        Ok(n) => {
            if n > 0 {
                Ok(n)
            } else {
                Err("bad number")
            }
        }
        Err(_) => Err("bad number"),
    }
}

fn double_text(text: &str) -> Result<i32, &str> {
    let n = parse_positive(text)?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double_text("oops"));
}
