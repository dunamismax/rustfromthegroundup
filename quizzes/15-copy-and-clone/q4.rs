fn main() {
    let a = [1, 2, 3];
    let mut b = a;
    b[0] = 99;
    println!("{} {}", a[0], b[0]);
}
