fn bad_slice(prefix: &str) -> &str {
    let local = format!("{prefix}-copy");
    &local[..]
}

fn main() {
    println!("{}", bad_slice("hi"));
}
