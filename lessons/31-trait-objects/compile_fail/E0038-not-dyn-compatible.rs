// Compile-fail example for Lesson 31: trait is not dyn compatible (`E0038`).
// What is wrong: `CloneableItem::duplicate` returns `Self` by value, whose
// size depends on the concrete type, so Rust cannot build a `dyn CloneableItem`
// vtable.
// Fix: return `Box<dyn CloneableItem>` instead of `Self`, or use static
// dispatch (`<T: CloneableItem>`) instead of a trait object.

trait CloneableItem {
    fn duplicate(&self) -> Self;
}

fn inspect_item(_item: &dyn CloneableItem) {}

fn main() {
    let _ = inspect_item;
}
