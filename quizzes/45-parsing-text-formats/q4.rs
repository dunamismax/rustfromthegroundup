fn main() {
    let s = "caf\u{00e9}!";
    let bang_byte = s.find('!').expect("contains !");
    let col = s[..bang_byte].chars().count() + 1;
    println!("col = {col}");
}
