fn main() {
    let raw = "hello\r\n";
    let clean = raw.trim_end_matches(['\r', '\n']);
    println!("{clean} ({})", clean.len());
}
