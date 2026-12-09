//! # Exercise 3: Fix Accessing a Private Struct Field (`E0616`)
//!
//! This starter fails to compile with error `E0616` because `Badge::level` is
//! a private field inside `mod badges`, so `describe_badge` cannot read
//! `badge.level` directly. Run `cargo check -p x27-3-e0616-fix-private-field`,
//! read the error, and use the public getter `badge.level()` instead.

pub mod badges {
    pub struct Badge {
        pub label: String,
        level: u8,
    }

    impl Badge {
        pub fn new(label: String, level: u8) -> Self {
            Self { label, level }
        }

        pub fn level(&self) -> u8 {
            self.level
        }
    }
}

pub fn describe_badge(badge: &badges::Badge) -> String {
    // Call the public getter `badge.level()` instead of accessing the private field.
    format!("{} (L{})", badge.label, badge.level())
}
