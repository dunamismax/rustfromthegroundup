fn main() {
    let raw: &[u8] = &[0xff, 0xfe];
    println!("valid_utf8 = {}", std::str::from_utf8(raw).is_ok());
}
