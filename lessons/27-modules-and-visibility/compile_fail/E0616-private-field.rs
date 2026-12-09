// Deliberate compile error E0616: reading a private field of a `pub struct`
// from outside its defining module.
// Fix: call the public getter `item.price_cents()` (or mark the field `pub`).

mod catalog {
    pub struct Item {
        pub name: String,
        price_cents: u32,
    }

    impl Item {
        pub fn new(name: String, price_cents: u32) -> Self {
            Self { name, price_cents }
        }

        pub fn price_cents(&self) -> u32 {
            self.price_cents
        }
    }
}

fn main() {
    let item = catalog::Item::new(String::from("Pen"), 125);
    println!("{}: {}", item.name, item.price_cents);
}
