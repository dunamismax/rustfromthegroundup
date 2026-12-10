fn main() {
    let mut buf = String::with_capacity(32);
    buf.push_str("HELLO");
    let before = buf.capacity();
    buf.clear();
    println!(
        "cap_preserved = {}, len = {}",
        buf.capacity() == before,
        buf.len()
    );
}
