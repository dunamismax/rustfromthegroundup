use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(5);
    let _read = cell.borrow();
    *cell.borrow_mut() = 10;
    println!("{}", *_read);
}
