use x57_3_newtype_macro::define_id;

define_id!(UserId, u64);
define_id!(OrderId, u32);

#[test]
fn generates_distinct_copy_and_comparable_id_types() {
    let u1 = UserId::new(42);
    let u2 = u1; // proves Copy
    assert_eq!(u1, u2);
    assert_eq!(u1.raw(), 42);

    let o1 = OrderId::new(7);
    assert_eq!(o1.raw(), 7);
    assert_ne!(o1, OrderId::new(8));
}
