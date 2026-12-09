fn main() {
    let orig = String::from("hi");
    let mut copy = orig.clone();
    copy.push('!');
    println!("{orig} {copy}");
}
