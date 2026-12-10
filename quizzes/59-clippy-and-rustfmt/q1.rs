fn total(nums: &[i32]) -> i32 {
    nums.iter().copied().sum()
}

fn main() {
    let vec_nums = vec![1, 2, 3];
    let arr_nums = [4, 5, 6];
    println!("v = {}, a = {}", total(&vec_nums), total(&arr_nums));
}
