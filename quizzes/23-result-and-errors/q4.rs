fn main() -> Result<(), std::num::ParseIntError> {
    let a = "10".parse::<i32>()?;
    let b = "5".parse::<i32>()?;
    println!("sum: {}", a + b);
    Ok(())
}
