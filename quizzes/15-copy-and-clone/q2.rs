fn main() {
    let a = (10, String::from("rust"));
    let b = a;
    println!("{} {}", a.0, b.1);
}
