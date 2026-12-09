use std::rc::Rc;

fn main() {
    let shared = Rc::new(String::from("data"));
    let c1 = Rc::strong_count(&shared);
    let c2 = {
        let _copy = Rc::clone(&shared);
        Rc::strong_count(&shared)
    };
    let c3 = Rc::strong_count(&shared);
    println!("{c1} {c2} {c3}");
}
