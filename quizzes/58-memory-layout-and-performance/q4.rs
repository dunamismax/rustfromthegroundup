fn main() {
    let empty: Vec<i32> = Vec::new();
    let pre: Vec<i32> = Vec::with_capacity(16);
    println!("empty = {}, pre = {}", empty.capacity(), pre.capacity() >= 16);
}
