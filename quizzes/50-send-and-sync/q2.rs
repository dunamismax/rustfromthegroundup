use std::cell::RefCell;
use std::thread;

fn main() {
    let cell = RefCell::new(5_i32);
    let h = thread::spawn(move || {
        *cell.borrow_mut() += 2;
        cell.into_inner()
    });
    let value = h.join().expect("join");
    println!("cell = {value}");
}
