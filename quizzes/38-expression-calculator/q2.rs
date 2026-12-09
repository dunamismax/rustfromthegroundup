fn main() {
    // Simulating left-associative parsing of `10 - 3 - 2`
    let result = [3, 2].iter().fold(10, |acc, &rhs| acc - rhs);
    println!("{result}");
}
