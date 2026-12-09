fn main() {
    let nums = [5; 3];
    let mut sum = 0;
    for n in nums {
        sum += n;
    }
    println!("{} {sum}", nums.len());
}
