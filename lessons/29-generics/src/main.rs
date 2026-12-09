//! # Lesson 29: Generics
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Writing reusable generic functions, structs, methods, and enums using type
//! parameters, specializing methods for a single concrete type, and how
//! monomorphization gives generics zero runtime cost.
//!
//! Run it with: `cargo run -p l29-generics`

// --- LESSON START ---

// --- Part 1: Concrete Functions First, Then Generic Functions ---
//
// Suppose we need a helper that swaps the two values in a pair. Without
// generics, we have to write a separate copy of the exact same logic for every
// concrete type we want to support:
fn swap_i32(pair: (i32, i32)) -> (i32, i32) {
    (pair.1, pair.0)
}

fn swap_string(pair: (String, String)) -> (String, String) {
    (pair.1, pair.0)
}

// Notice that the body `(pair.1, pair.0)` never depends on whether the values
// are `i32` or `String`! A GENERIC function replaces a concrete type with a
// placeholder called a TYPE PARAMETER, written inside angle brackets `<T>`
// right after the function name.
//
// Read `fn swap_pair<T>(pair: (T, T)) -> (T, T)` as: "for any type `T`, take a
// tuple of two `T`s and return a tuple of two `T`s."
fn swap_pair<T>(pair: (T, T)) -> (T, T) {
    (pair.1, pair.0)
}

// Generic functions work with slices and standard library generic types like
// `Option` too. Notice we do NOT need to know anything about `T` just to borrow
// the first element of a slice.
fn first_item<T>(items: &[T]) -> Option<&T> {
    items.first()
}

// --- Part 2: Generic Structs and `impl<T>` Blocks ---
//
// The same duplication shows up with structs. If you want a value paired with
// a label, a concrete struct only works for one value type:
struct IntReading {
    label: String,
    value: i32,
}

impl IntReading {
    fn new(label: &str, value: i32) -> Self {
        Self {
            label: String::from(label),
            value,
        }
    }
}

// Making the struct generic over `<T>` lets one definition hold an `i32`, a
// `String`, a `bool`, or any custom struct you write later.
#[derive(Debug)]
struct Tagged<T> {
    label: String,
    value: T,
}

// To define methods for EVERY `Tagged<T>`, put `<T>` right after `impl`:
// `impl<T> Tagged<T>`. Inside the block, `Self` means `Tagged<T>`.
impl<T> Tagged<T> {
    fn new(label: &str, value: T) -> Self {
        Self {
            label: String::from(label),
            value,
        }
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn value(&self) -> &T {
        &self.value
    }

    fn into_value(self) -> T {
        self.value
    }
}

// You can also write an `impl` block for ONE concrete type without `<T>` after
// `impl`. `is_positive` exists ONLY on `Tagged<i32>`, not on `Tagged<String>`.
impl Tagged<i32> {
    fn is_positive(&self) -> bool {
        self.value > 0
    }
}

// A struct can declare multiple type parameters, separated by commas.
// Both fields can then hold completely different types, and a method can even
// introduce its OWN type parameters (`<C, D>`) on top of the struct's `<A, B>`.
#[derive(Debug)]
struct Pair<A, B> {
    left: A,
    right: B,
}

impl<A, B> Pair<A, B> {
    fn new(left: A, right: B) -> Self {
        Self { left, right }
    }

    fn mix<C, D>(self, other: Pair<C, D>) -> Pair<A, D> {
        Pair {
            left: self.left,
            right: other.right,
        }
    }
}

// --- Part 3: Generic Enums ---
//
// You have already used two generic enums from the standard library:
// `Option<T>` (Lesson 22) and `Result<T, E>` (Lesson 23).
// You can define your own the exact same way.
#[derive(Debug)]
enum Slot<T> {
    Filled(T),
    Empty,
}

impl<T> Slot<T> {
    fn is_filled(&self) -> bool {
        matches!(self, Self::Filled(_))
    }

    fn into_option(self) -> Option<T> {
        match self {
            Self::Filled(value) => Some(value),
            Self::Empty => None,
        }
    }
}

// --- Part 4: Zero Runtime Cost (Monomorphization) ---
//
// How fast are Rust generics? Just as fast as writing separate concrete
// functions by hand. During compilation, Rust performs MONOMORPHIZATION: it
// inspects every concrete type you actually use with `swap_pair<T>` or
// `Tagged<T>` and generates a specialized machine-code copy for each one (such
// as `swap_pair::<i32>` and `swap_pair::<&str>`). There are no runtime type
// checks and no hidden heap allocations -- you pay only for the concrete types
// your program actually uses.

fn main() {
    // 1. Concrete functions work, but force you to duplicate code per type.
    let concrete_nums = swap_i32((1, 2));
    let concrete_strings = swap_string((String::from("left"), String::from("right")));
    println!("Concrete swaps: {concrete_nums:?} and {concrete_strings:?}");

    // 2. One generic function handles both types; the compiler infers `T`.
    let generic_nums = swap_pair((10, 20));
    let generic_words = swap_pair(("first", "second"));
    println!("Generic swaps: {generic_nums:?} and {generic_words:?}");

    let numbers = [10, 20, 30];
    let words = ["rust", "cargo"];
    println!(
        "First items: {:?} and {:?}",
        first_item(&numbers),
        first_item(&words)
    );

    // 3. Concrete struct vs generic struct with a specialized `impl Tagged<i32>`.
    let reading = IntReading::new("temp", 22);
    println!("Concrete reading: {} = {}", reading.label, reading.value);

    let count = Tagged::new("steps", 4200);
    println!(
        "Tagged count: {} = {} (positive: {})",
        count.label(),
        count.value(),
        count.is_positive()
    );

    let note = Tagged::new("city", String::from("Lisbon"));
    let note_label = String::from(note.label());
    let note_value = note.into_value();
    println!("Tagged note: {note_label} = {note_value}");

    // 4. Multiple type parameters on structs and methods.
    let p1 = Pair::new("alpha", 10);
    let p2 = Pair::new(3.5_f64, true);
    let mixed = p1.mix(p2);
    println!("Mixed pair: ({:?}, {})", mixed.left, mixed.right);

    // 5. Generic enums; use turbofish (`::<i32>`) when no value implies `T`.
    let filled = Slot::Filled(99);
    let empty = Slot::<i32>::Empty;
    let filled_flag = filled.is_filled();
    let empty_flag = empty.is_filled();
    println!(
        "Slots: filled={filled_flag} -> {:?}, empty={empty_flag} -> {:?}",
        filled.into_option(),
        empty.into_option()
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Start from a concrete function or struct; extract a type parameter `<T>`
//   when the logic is identical across different types.
// - Generic structs use `impl<T> Type<T>` for methods that work on every `T`,
//   and `impl Type<Concrete>` for methods that only apply to one concrete type.
// - A struct or function can have multiple type parameters (`Pair<A, B>`), and
//   methods can declare extra type parameters of their own (`fn mix<C, D>`).
// - Generic enums like `Option<T>`, `Result<T, E>`, and `Slot<T>` hold values
//   of type `T` inside variants; use turbofish (`Slot::<i32>::Empty`) when `T`
//   cannot be inferred from context.
// - Monomorphization compiles each concrete instantiation into specialized
//   machine code, so Rust generics carry zero runtime overhead.

// Automated tests (`cargo test -p l29-generics`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{IntReading, Pair, Slot, Tagged, first_item, swap_i32, swap_pair, swap_string};

    #[test]
    fn concrete_and_generic_swap_agree() {
        assert_eq!(swap_i32((1, 2)), swap_pair((1, 2)));
        assert_eq!(
            swap_string((String::from("a"), String::from("b"))),
            swap_pair((String::from("a"), String::from("b")))
        );
        assert_eq!(swap_pair((true, false)), (false, true));
    }

    #[test]
    fn first_item_works_on_different_slice_types() {
        let nums = [5, 10, 15];
        assert_eq!(first_item(&nums), Some(&5));
        assert_eq!(first_item(&[] as &[i32]), None);

        let names = ["ada", "grace"];
        assert_eq!(first_item(&names), Some(&"ada"));
    }

    #[test]
    fn tagged_generic_and_specialized_methods_work() {
        let reading = IntReading::new("floor", 3);
        assert_eq!(reading.label, "floor");
        assert_eq!(reading.value, 3);

        let pos = Tagged::new("gain", 7);
        assert_eq!(pos.label(), "gain");
        assert_eq!(*pos.value(), 7);
        assert!(pos.is_positive());

        let neg = Tagged::new("loss", -2);
        assert!(!neg.is_positive());

        let text = Tagged::new("tag", String::from("ok"));
        assert_eq!(text.into_value(), "ok");
    }

    #[test]
    fn pair_mix_combines_distinct_type_parameters() {
        let mixed = Pair::new("key", 1_u8).mix(Pair::new(false, 42_i32));
        assert_eq!(mixed.left, "key");
        assert_eq!(mixed.right, 42_i32);
    }

    #[test]
    fn slot_enum_reports_filled_and_converts_to_option() {
        let filled = Slot::Filled(String::from("token"));
        assert!(filled.is_filled());
        assert_eq!(filled.into_option(), Some(String::from("token")));

        let empty = Slot::<String>::Empty;
        assert!(!empty.is_filled());
        assert_eq!(empty.into_option(), None);
    }
}
