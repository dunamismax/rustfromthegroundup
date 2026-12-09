fn main() {
    let out: Vec<i32> = [1, 2, 3, 4]
        .iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * 2)
        .collect();
    println!("{out:?}");
}
