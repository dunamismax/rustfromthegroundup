//! # Lesson 20: Methods
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Attaching behavior to structs with `impl` blocks, `&self`, `&mut self`,
//! and consuming `self` receivers, associated functions, constructors by
//! convention (`new`), and why calling a missing method fails with `E0599`.
//!
//! Run it with: `cargo run -p l20-methods`

// --- LESSON START ---

// --- Part 1: Attaching Behavior With `impl` ---
//
// In Lesson 19 you passed `&Book` to standalone functions like
// `describe_book(&book)`. When a function belongs directly to a type, Rust
// lets you place it inside an `impl` block for that type.
//
// Any function inside `impl WaterTank` is an ASSOCIATED FUNCTION.
// - If its first parameter is `self`, `&self`, or `&mut self`, it is a METHOD,
//   and that first parameter is called the RECEIVER. You call methods with
//   dot syntax: `tank.summary()`.
// - If it does NOT take `self`, you call it on the type name with `::`:
//   `WaterTank::new(...)`.
#[derive(Debug)]
struct WaterTank {
    label: String,
    capacity_liters: u32,
    current_liters: u32,
}

impl WaterTank {
    // --- Part 2: Constructors by Convention ---
    //
    // Rust has no special `constructor` keyword. By convention, an associated
    // function named `new` acts as a CONSTRUCTOR that builds and returns
    // `Self` (capital `Self` is an alias for the type of this `impl` block,
    // here `WaterTank`).
    //
    // You can also offer additional named constructors like `full` when more
    // than one starting state makes sense.
    fn new(label: String, capacity_liters: u32) -> Self {
        Self {
            label,
            capacity_liters,
            current_liters: 0,
        }
    }

    fn full(label: String, capacity_liters: u32) -> Self {
        Self {
            label,
            capacity_liters,
            current_liters: capacity_liters,
        }
    }

    // --- Part 3: Borrowing Read-Only With `&self` ---
    //
    // `&self` is shorthand for `self: &Self`. The method reads the tank's
    // fields without modifying them or taking ownership.
    //
    // Rust uses automatic referencing when you write `tank.remaining_space()`:
    // you do NOT need to write `(&tank).remaining_space()`.
    fn remaining_space(&self) -> u32 {
        self.capacity_liters - self.current_liters
    }

    fn percent_full(&self) -> u32 {
        if self.capacity_liters == 0 {
            return 0;
        }
        (self.current_liters * 100) / self.capacity_liters
    }

    fn summary(&self) -> String {
        format!(
            "{} [{}/{} L] ({}%)",
            self.label,
            self.current_liters,
            self.capacity_liters,
            self.percent_full()
        )
    }

    // Methods can take extra parameters too, including another `&Self`.
    fn has_more_than(&self, other: &Self) -> bool {
        self.current_liters > other.current_liters
    }

    // --- Part 4: Mutating In Place With `&mut self` ---
    //
    // `&mut self` is shorthand for `self: &mut Self`. Calling a `&mut self`
    // method requires a mutable binding (`let mut tank = ...`); otherwise the
    // compiler rejects the call with `E0596`.
    fn add_water(&mut self, liters: u32) -> u32 {
        let space = self.remaining_space();
        let added = if liters < space { liters } else { space };
        self.current_liters += added;
        added
    }

    fn drain(&mut self, liters: u32) -> u32 {
        let drained = if liters < self.current_liters {
            liters
        } else {
            self.current_liters
        };
        self.current_liters -= drained;
        drained
    }

    // --- Part 5: Taking Ownership With `self` ---
    //
    // Taking plain `self` (shorthand for `self: Self`) MOVES the value into
    // the method. Use this when transforming or retiring a value so it cannot
    // be used again afterward -- and notice we can move `self.label` directly
    // without cloning!
    fn into_decommissioned_label(self) -> String {
        format!(
            "{} (decommissioned at {} L)",
            self.label, self.current_liters
        )
    }
}

fn main() {
    let mut main_tank = WaterTank::new(String::from("Main Tank"), 100);
    println!("Initial: {}", main_tank.summary());

    let added_first = main_tank.add_water(70);
    println!("Added {added_first} L -> {}", main_tank.summary());

    let added_second = main_tank.add_water(50);
    println!("Added {added_second} L (capped) -> {}", main_tank.summary());

    let drained = main_tank.drain(25);
    println!("Drained {drained} L -> {}", main_tank.summary());

    let reserve = WaterTank::full(String::from("Reserve Tank"), 40);
    println!(
        "Main Tank has more than Reserve Tank: {}",
        main_tank.has_more_than(&reserve)
    );

    // `into_decommissioned_label` takes `self` by value, consuming `main_tank`.
    let retired = main_tank.into_decommissioned_label();
    println!("Retired: {retired}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Put methods and associated functions for a type inside `impl TypeName`.
// - Functions without `self` are associated functions called with `Type::fn()`
//   (constructors are named `new` by convention and return `Self`).
// - Choose the receiver that fits: `&self` to read, `&mut self` to mutate in
//   place, and `self` to consume and transform the value.
// - Calling a method that does not exist (or calling a non-method associated
//   function with dot syntax) fails at compile time with `E0599`.

// Automated tests (`cargo test -p l20-methods`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::WaterTank;

    #[test]
    fn constructors_initialize_empty_and_full_tanks() {
        let empty = WaterTank::new(String::from("A"), 80);
        assert_eq!(empty.current_liters, 0);
        assert_eq!(empty.remaining_space(), 80);
        assert_eq!(empty.percent_full(), 0);

        let full = WaterTank::full(String::from("B"), 50);
        assert_eq!(full.current_liters, 50);
        assert_eq!(full.remaining_space(), 0);
        assert_eq!(full.percent_full(), 100);
    }

    #[test]
    fn add_water_and_drain_clamp_to_bounds() {
        let mut tank = WaterTank::new(String::from("Test"), 60);
        assert_eq!(tank.add_water(40), 40);
        assert_eq!(tank.add_water(50), 20);
        assert_eq!(tank.current_liters, 60);

        assert_eq!(tank.drain(15), 15);
        assert_eq!(tank.drain(100), 45);
        assert_eq!(tank.current_liters, 0);
    }

    #[test]
    fn zero_capacity_tank_does_not_divide_by_zero() {
        let tank = WaterTank::new(String::from("Zero"), 0);
        assert_eq!(tank.percent_full(), 0);
    }

    #[test]
    fn comparing_and_consuming_methods_work() {
        let a = WaterTank::full(String::from("Alpha"), 30);
        let b = WaterTank::new(String::from("Beta"), 30);
        assert!(a.has_more_than(&b));
        assert!(!b.has_more_than(&a));

        let retired = a.into_decommissioned_label();
        assert_eq!(retired, "Alpha (decommissioned at 30 L)");
    }
}
