fn main() {
    let mut nums = vec![3, 1, 2];
    for n in &mut nums {
        *n *= 2;
    }
    nums.sort();
    println!("{nums:?}");
}
