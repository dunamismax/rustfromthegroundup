use std::rc::Rc;

fn main() {
    let strong = Rc::new(42);
    let weak = Rc::downgrade(&strong);
    let before = weak.upgrade().is_some();
    drop(strong);
    let after = weak.upgrade().is_some();
    println!("{before} {after}");
}
