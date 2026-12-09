fn tally_a(text: &str, counts: &mut [usize; 26]) {
    for byte in text.bytes() {
        if byte == b'a' || byte == b'A' {
            counts[0] += 1;
        }
    }
}

fn main() {
    let mut counts = [0_usize; 26];
    tally_a("Bananas!", &mut counts);
    println!("{}", counts[0]);
}
