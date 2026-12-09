struct Meter {
    value: u32,
}

impl Meter {
    fn zero() -> Self {
        Self { value: 0 }
    }
}

fn main() {
    let m = Meter::zero();
    let reset = m.zero();
    println!("{}", reset.value);
}
