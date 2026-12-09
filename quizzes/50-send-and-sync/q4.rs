use std::rc::Rc;

struct Wrapper {
    _inner: Rc<usize>,
}

fn assert_send<T: Send>() {}

fn main() {
    assert_send::<Wrapper>();
    println!("ok");
}
