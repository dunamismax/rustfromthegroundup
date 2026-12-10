fn main() {
    let mut samples = [500, 10, 20, 15, 12];
    samples.sort();
    println!("median = {}", samples[samples.len() / 2]);
}
