// Deliberate compile error E0603: calling a private function inside a module.
// Fix: mark `pub fn apply_discount` inside `mod pricing`.

mod pricing {
    fn apply_discount(cents: u32) -> u32 {
        cents.saturating_sub(100)
    }
}

fn main() {
    let final_price = pricing::apply_discount(500);
    println!("{final_price}");
}
