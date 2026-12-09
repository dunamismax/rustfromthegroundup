use std::thread;

fn main() {
    let nums = vec![1, 2, 3, 4, 5];
    let handle = thread::spawn(move || nums.iter().sum::<i32>());
    let total = handle.join().expect("thread should finish");
    println!("sum = {total}");
}
