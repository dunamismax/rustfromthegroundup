fn bad_step(state: u64) -> u64 {
    state * 6_364_136_223_846_793_005
}

fn main() {
    let next = bad_step(42);
    println!("{next}");
}
