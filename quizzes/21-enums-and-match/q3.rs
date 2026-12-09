fn main() {
    let n = 9;
    let label = match n {
        1 => "one",
        2 => "two",
        _ => "other",
    };
    println!("{label}");
}
