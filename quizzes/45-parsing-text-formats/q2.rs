fn main() {
    let s = "\u{00e9}";
    let _bad = &s[..1];
}
