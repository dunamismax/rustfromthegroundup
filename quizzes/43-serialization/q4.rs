#[derive(Debug)]
enum Role {
    Guest,
}

fn make_default<T: Default>() -> T {
    T::default()
}

fn main() {
    let r: Role = make_default();
    println!("{r:?}");
}
