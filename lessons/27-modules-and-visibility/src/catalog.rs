//! Submodule `catalog` (`src/catalog.rs`), loaded by `pub mod catalog;` in `src/lib.rs`.

// --- Part 3: Private by Default and Struct Field Visibility ---
//
// In Rust, EVERY item (function, struct, module) and EVERY struct field is
// private by default unless marked `pub`.
//
// Here `Item` is `pub`, and `name` is `pub`, while `unit_price_cents` and
// `quantity` are PRIVATE. Because callers outside `catalog` cannot write
// `item.quantity = 0` directly (`E0616`), `Item::new` can guarantee that every
// `Item` always has a non-empty name and `quantity >= 1`.
#[derive(Debug)]
pub struct Item {
    pub name: String,
    unit_price_cents: u32,
    quantity: u32,
}

// A private helper function: visible inside `catalog` (and its child modules),
// but hidden from `formatting`, `lib.rs`, and `main.rs` (`E0603`).
fn validate_non_empty(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(String::from("item name cannot be empty"));
    }
    Ok(())
}

impl Item {
    pub fn new(name: String, unit_price_cents: u32, quantity: u32) -> Result<Self, String> {
        validate_non_empty(&name)?;
        if quantity == 0 {
            return Err(String::from("item quantity must be at least 1"));
        }
        Ok(Self {
            name,
            unit_price_cents,
            quantity,
        })
    }

    // Public read-only getters expose the private fields safely.
    pub fn unit_price_cents(&self) -> u32 {
        self.unit_price_cents
    }

    pub fn quantity(&self) -> u32 {
        self.quantity
    }

    pub fn line_total_cents(&self) -> u32 {
        self.unit_price_cents * self.quantity
    }
}

#[cfg(test)]
mod tests {
    // Child modules can access private items in their parent module via `super::`.
    use super::{Item, validate_non_empty};

    #[test]
    fn child_module_can_test_private_helper() {
        assert!(validate_non_empty("Pen").is_ok());
        assert!(validate_non_empty("   ").is_err());
    }

    #[test]
    fn computes_line_total() {
        let item = Item::new(String::from("Pen"), 125, 3).expect("valid item");
        assert_eq!(item.unit_price_cents(), 125);
        assert_eq!(item.quantity(), 3);
        assert_eq!(item.line_total_cents(), 375);
    }
}
