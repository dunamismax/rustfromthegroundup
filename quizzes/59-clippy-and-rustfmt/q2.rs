fn main() {
    let nums = [2, 6, 4, 14];
    let sum: i32 = nums.iter().copied().filter(|&n| n >= 5).sum();
    println!("sum = {sum}");
}
