use x31_2_borrowed_trait_object::{Priced, most_expensive_cents, total_cents};

struct Book {
    cents: u32,
}

struct Subscription {
    monthly_cents: u32,
    months: u32,
}

impl Priced for Book {
    fn price_cents(&self) -> u32 {
        self.cents
    }
}

impl Priced for Subscription {
    fn price_cents(&self) -> u32 {
        self.monthly_cents * self.months
    }
}

#[test]
fn sums_and_finds_max_across_mixed_borrowed_trait_objects() {
    let book = Book { cents: 1500 };
    let sub = Subscription {
        monthly_cents: 400,
        months: 6,
    };
    let cheap = Book { cents: 500 };

    let cart: [&dyn Priced; 3] = [&book, &sub, &cheap];
    assert_eq!(
        total_cents(&cart),
        4400,
        "expected 1500 + 2400 + 500 = 4400 cents"
    );
    assert_eq!(
        most_expensive_cents(&cart),
        Some(2400),
        "expected 2400 cents as the highest price"
    );
}

#[test]
fn handles_empty_slice_cleanly() {
    let empty: [&dyn Priced; 0] = [];
    assert_eq!(total_cents(&empty), 0);
    assert_eq!(most_expensive_cents(&empty), None);
}
