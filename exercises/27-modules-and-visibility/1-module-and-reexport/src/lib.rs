//! # Exercise 1: Build a Module With Private Fields and a Re-export
//!
//! Complete `pub mod inventory` below and keep `pub use inventory::StockItem;`
//! at the crate root:
//! - `StockItem` has a public `pub name: String` field and a private
//!   `count: u32` field.
//! - `StockItem::new(name: String, count: u32) -> Self` constructs a
//!   `StockItem`.
//! - `count(&self) -> u32` returns the private `count`.
//! - `add(&mut self, amount: u32)` adds `amount` to `count`.

pub mod inventory {
    #[derive(Debug)]
    pub struct StockItem {
        pub name: String,
        count: u32,
    }

    impl StockItem {
        pub fn new(name: String, count: u32) -> Self {
            let _ = (name, count);
            todo!()
        }

        pub fn count(&self) -> u32 {
            let _ = self.count;
            todo!()
        }

        pub fn add(&mut self, amount: u32) {
            let _ = amount;
            todo!()
        }
    }
}

pub use inventory::StockItem;
