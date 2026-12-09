fn count_even(values: &[i32]) -> usize {
    let mut count = 0;
    for value in values {
        if *value % 2 == 0 {
            count += 1;
        }
    }
    count
}

fn main() {
    let nums = [1, 2, 3, 4, 5];
    println!("{}", count_even(&nums[1..4]));
}
