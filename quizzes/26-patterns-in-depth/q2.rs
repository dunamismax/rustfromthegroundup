fn main() {
    let reading = Some(7);
    match reading {
        Some(x) if x % 2 == 0 => println!("even: {x}"),
        Some(x) => println!("odd: {x}"),
        None => println!("none"),
    }
}
