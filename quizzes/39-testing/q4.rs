fn main() {
    if cfg!(test) {
        println!("test build");
    } else {
        println!("normal build");
    }
}
