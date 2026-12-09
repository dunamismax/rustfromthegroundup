fn main() {
    let s = "\u{00e9}";
    println!("safe: boundary={}", s.is_char_boundary(1));
}
