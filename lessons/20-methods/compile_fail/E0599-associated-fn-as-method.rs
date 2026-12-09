// Deliberate compile error E0599: calling an associated function (with no
// `self` receiver) using dot syntax on a value.
// Fix: call `WaterTank::new(...)` with `::` on the type name instead of
// `tank.new(...)`.

struct WaterTank {
    capacity: u32,
}

impl WaterTank {
    fn new(capacity: u32) -> Self {
        Self { capacity }
    }
}

fn main() {
    let tank = WaterTank::new(100);
    let second = tank.new(50);
    println!("{}", second.capacity);
}
