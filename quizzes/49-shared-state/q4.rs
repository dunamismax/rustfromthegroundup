use std::sync::RwLock;

fn main() {
    let cell = RwLock::new(10_i32);
    let r1 = cell.read().expect("read 1");
    let r2 = cell.read().expect("read 2");
    println!("sum = {}", *r1 + *r2);
}
