fn parse_num(text: &str) -> i32 {
    let n = text.parse::<i32>()?;
    n
}

fn main() {
    println!("{}", parse_num("42"));
}
