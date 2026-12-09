fn read_at(arr: [i32; 3], idx: usize) -> i32 {
    arr[idx]
}

fn main() {
    let nums = [10, 20, 30];
    let value = read_at(nums, 3);
    println!("{value}");
}
