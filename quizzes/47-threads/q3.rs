use std::thread;

fn main() {
    let data = [1, 2, 3, 4, 5, 6];
    let total = thread::scope(|s| {
        let a = s.spawn(|| data[..3].iter().sum::<i32>());
        let b = s.spawn(|| data[3..].iter().sum::<i32>());
        a.join().expect("a") + b.join().expect("b")
    });
    println!("total = {total}, len = {}", data.len());
}
