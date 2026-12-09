use std::thread;

fn main() {
    let mut arr = [1, 2, 3, 4];
    thread::scope(|s| {
        let (left, right) = arr.split_at_mut(2);
        s.spawn(|| {
            for x in left {
                *x *= 2;
            }
        });
        s.spawn(|| {
            for x in right {
                *x *= 10;
            }
        });
    });
    println!("{arr:?}");
}
