fn main() {
    let buf = String::with_capacity(20);
    println!("{} {}", buf.len(), buf.capacity() >= 20);
}
