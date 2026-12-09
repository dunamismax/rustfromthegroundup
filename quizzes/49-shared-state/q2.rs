use std::rc::Rc;
use std::thread;

fn main() {
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    let h = thread::spawn(move || println!("{b}"));
    h.join().expect("join");
}
