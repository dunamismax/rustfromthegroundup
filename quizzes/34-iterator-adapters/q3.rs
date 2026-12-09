fn main() {
    let a = [1, 2, 3];
    let b = [10, 20];
    let pairs: Vec<(i32, i32)> = a.iter().copied().zip(b.iter().copied()).collect();
    println!("{pairs:?}");
}
