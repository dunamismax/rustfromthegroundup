fn main() {
    let identity = |x| x;
    let a = identity(5);
    let b = identity("hi");
    println!("{a} {b}");
}
