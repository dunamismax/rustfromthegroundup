fn main() {
    let mut s = String::from("hi there");
    let head = &s[..2];
    s.clear();
    println!("{head}");
}
