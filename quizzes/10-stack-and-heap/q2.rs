use std::mem::size_of_val;

fn main() {
    let short = String::from("hi");
    let mut long = String::new();
    for _ in 0..100 {
        long.push_str("hi");
    }
    println!("{}", size_of_val(&short) == size_of_val(&long));
}
