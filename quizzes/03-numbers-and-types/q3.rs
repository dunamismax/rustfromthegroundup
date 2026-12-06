fn main() {
    let max: u8 = 255;
    println!("{} {}", max.wrapping_add(1), max.saturating_add(1));
}
