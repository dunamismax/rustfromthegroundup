fn main() {
    let line = "Rust makes tools fast";
    let query = "RUST";
    if line.to_lowercase().contains(&query.to_lowercase()) {
        println!("{line}");
    } else {
        println!("no match");
    }
}
