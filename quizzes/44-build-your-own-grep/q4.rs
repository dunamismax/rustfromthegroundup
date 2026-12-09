fn main() {
    let raw: &[u8] = &[0xff, 0xfe, b'a'];
    match std::str::from_utf8(raw) {
        Ok(s) if s.contains('a') => println!("matched"),
        Ok(_) => println!("no match"),
        Err(_) => println!("skipped non-utf8"),
    }
}
