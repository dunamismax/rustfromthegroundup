struct Meters(i32);

impl From<i32> for Meters {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

fn main() {
    let dist: Meters = 15.into();
    println!("{}m", dist.0);
}
