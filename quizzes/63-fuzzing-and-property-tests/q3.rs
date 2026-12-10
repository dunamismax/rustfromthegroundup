fn main() {
    let original = vec![10, 20, 30, 40];
    let mut copy = original.clone();
    copy.reverse();
    copy.reverse();
    println!("roundtrip_ok = {}", copy == original);
}
