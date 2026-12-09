const MULT: u64 = 6_364_136_223_846_793_005;
const INC: u64 = 1_442_695_040_888_963_407;

fn step(state: u64) -> u64 {
    state.wrapping_mul(MULT).wrapping_add(INC)
}

fn main() {
    let a = step(42);
    let b = step(42);
    println!("{}", a == b);
}
