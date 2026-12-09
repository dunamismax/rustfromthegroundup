fn main() {
    let s = String::from("hi");
    drop(s);
    println!("{s}");
}
