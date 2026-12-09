use x27_1_module_and_reexport::StockItem;

#[test]
fn constructs_and_updates_reexported_stock_item() {
    let mut item = StockItem::new(String::from("Cable"), 4);
    assert_eq!(item.name, "Cable", "public name field should be readable");
    assert_eq!(item.count(), 4, "count() getter should return 4");

    item.add(6);
    assert_eq!(item.count(), 10, "count() should be 10 after add(6)");
}
