use std::collections::HashMap;
use x25_2_inventory_updates::{restock, take_item};

#[test]
fn restocks_new_and_existing_items() {
    let mut stock = HashMap::new();
    restock(&mut stock, "bolts", 10);
    restock(&mut stock, "bolts", 5);
    assert_eq!(
        stock.get("bolts"),
        Some(&15),
        "expected bolts count to accumulate to 15"
    );
}

#[test]
fn takes_items_safely_and_rejects_shortages() {
    let mut stock = HashMap::new();
    restock(&mut stock, "nuts", 8);

    assert_eq!(
        take_item(&mut stock, "nuts", 3),
        Ok(5),
        "expected 5 nuts remaining after taking 3 from 8"
    );
    assert!(
        take_item(&mut stock, "nuts", 6).is_err(),
        "taking 6 when only 5 remain should return Err"
    );
    assert_eq!(
        stock.get("nuts"),
        Some(&5),
        "failed take_item should leave existing stock unchanged"
    );
    assert!(
        take_item(&mut stock, "washers", 1).is_err(),
        "missing item should return Err"
    );
}
