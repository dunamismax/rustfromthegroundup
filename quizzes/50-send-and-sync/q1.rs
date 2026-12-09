use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

fn main() {
    let cell = Arc::new(RefCell::new(0_i32));
    let shared = Arc::clone(&cell);
    let h = thread::spawn(move || {
        *shared.borrow_mut() += 1;
    });
    h.join().expect("join");
    println!("{}", cell.borrow());
}
