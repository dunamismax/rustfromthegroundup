//! # Lesson 19: Structs
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Grouping related values into custom types with structs, field init
//! shorthand, struct update syntax, tuple structs, and `#[derive(Debug)]`
//! formatting with `{:?}` and `{:#?}`.
//!
//! Run it with: `cargo run -p l19-structs`

// --- LESSON START ---

// --- Part 1: Defining a Struct ---
//
// In Lesson 8 you grouped values with tuples, like `("Ada", 320, true)`.
// Tuples are handy for quick pairs, but `.0` and `.1` do not tell a reader
// what each piece means.
//
// A STRUCT lets you define a new named type whose pieces have explicit names
// and types. Each named piece inside a struct is called a FIELD.
//
// `#[derive(Debug)]` is an ATTRIBUTE attached to the struct. It asks the
// compiler to DERIVE (automatically generate) debug formatting code so you can
// print a `Book` with `{:?}` or `{:#?}`. (Plain `{}` requires implementing
// `Display`, which Lesson 37 teaches.)
#[derive(Debug)]
struct Book {
    title: String,
    author: String,
    pages: u32,
}

// --- Part 2: Creating Structs and Field Init Shorthand ---
//
// To build a struct value, write its name followed by `{ field: value, ... }`.
// When a local variable or parameter has the EXACT same name as the field,
// Rust lets you use FIELD INIT SHORTHAND: write just `title,` instead of
// `title: title,`.
fn build_book(title: String, author: String, pages: u32) -> Book {
    Book {
        title,
        author,
        pages,
    }
}

// Borrowing a struct (`&Book`) lets a function inspect its fields without
// taking ownership of the `Book` or its `String` fields.
fn describe_book(book: &Book) -> String {
    format!("{} by {} ({} pages)", book.title, book.author, book.pages)
}

// --- Part 3: Mutating Fields and Struct Update Syntax ---
//
// Mutability applies to the whole struct variable, not individual fields:
// if `let mut book = ...`, you can change any field with `book.pages = 350;`.
// If the binding is not `mut`, none of its fields can be modified (`E0594`).
//
// When you want a new struct that keeps most fields from an existing one,
// STRUCT UPDATE SYNTAX (`..original`) fills in every field you did not list:
//
//   Book { title: new_title, pages: new_pages, ..original }
//
// Ownership still applies! Because `author` is a `String` (not `Copy`),
// `..original` MOVES `original.author` into the new `Book`. After that move,
// `original` can no longer be used as a whole (unless you cloned `author`
// explicitly).
fn publish_sequel(original: Book, sequel_title: String, sequel_pages: u32) -> Book {
    Book {
        title: sequel_title,
        pages: sequel_pages,
        ..original
    }
}

// --- Part 4: Tuple Structs ---
//
// A TUPLE STRUCT is a named struct whose fields have types but no names,
// accessed with `.0`, `.1`, `.2` just like a tuple.
//
// Why use a tuple struct instead of a plain `f64` or `(u8, u8, u8)`?
// Type safety! `Kilometers(12.5)` and `Meters(12.5)` are two completely
// separate types, so the compiler stops you from accidentally passing meters
// where kilometers are expected.
#[derive(Debug)]
struct Kilometers(f64);

#[derive(Debug)]
struct Meters(f64);

#[derive(Debug)]
struct Rgb(u8, u8, u8);

fn kilometers_to_meters(distance: &Kilometers) -> Meters {
    Meters(distance.0 * 1000.0)
}

fn format_rgb(color: &Rgb) -> String {
    format!("rgb({}, {}, {})", color.0, color.1, color.2)
}

fn main() {
    // 1. Build a mutable struct and read its fields with dot notation.
    let mut book = build_book(
        String::from("Rust Systems"),
        String::from("Ada Lovelace"),
        320,
    );
    println!("Book: {}", describe_book(&book));

    // 2. Update a field on a `mut` binding.
    book.pages = 350;
    println!("Updated pages: {}", book.pages);

    // 3. Create a related struct with struct update syntax (`..book`).
    //    `book.author` moves into `sequel`; `book.title` is dropped at `}`.
    let sequel = publish_sequel(book, String::from("Rust Systems II"), 410);
    println!("Sequel: {}", describe_book(&sequel));

    // 4. Tuple structs give distinct types to otherwise plain numbers.
    let trip = Kilometers(12.5);
    let trip_meters = kilometers_to_meters(&trip);
    println!("Distance: {:.1} km ({:.1} m)", trip.0, trip_meters.0);

    let sky = Rgb(30, 144, 255);
    println!("Color: {}", format_rgb(&sky));

    // 5. Debug formatting enabled by `#[derive(Debug)]`:
    //    `{:?}` prints on one compact line; `{:#?}` pretty-prints across lines.
    println!("Compact debug: {sequel:?}");
    println!("Pretty debug:\n{sequel:#?}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - A `struct` bundles named fields into one custom type; access fields with
//   `value.field`.
// - Field init shorthand lets you write `title` instead of `title: title` when
//   the variable name matches the field name.
// - Struct update syntax (`..other`) copies or moves the remaining fields from
//   `other`; non-`Copy` fields like `String` are moved out of `other`.
// - Tuple structs (`struct Kilometers(f64)`) create distinct named types that
//   prevent mixing up values that happen to share an underlying type.
// - Add `#[derive(Debug)]` to inspect any struct with `{:?}` (compact) or
//   `{:#?}` (pretty-printed).

// Automated tests (`cargo test -p l19-structs`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{
        Kilometers, Rgb, build_book, describe_book, format_rgb, kilometers_to_meters,
        publish_sequel,
    };

    #[test]
    fn build_and_describe_book() {
        let book = build_book(String::from("Cargo Guide"), String::from("Grace"), 180);
        assert_eq!(book.title, "Cargo Guide");
        assert_eq!(book.author, "Grace");
        assert_eq!(book.pages, 180);
        assert_eq!(describe_book(&book), "Cargo Guide by Grace (180 pages)");
    }

    #[test]
    fn publish_sequel_reuses_author_via_struct_update() {
        let first = build_book(String::from("Part One"), String::from("Linus"), 200);
        let second = publish_sequel(first, String::from("Part Two"), 260);
        assert_eq!(second.title, "Part Two");
        assert_eq!(second.author, "Linus");
        assert_eq!(second.pages, 260);
    }

    #[test]
    fn tuple_structs_convert_and_format() {
        let km = Kilometers(2.5);
        let m = kilometers_to_meters(&km);
        assert_eq!(m.0, 2500.0);

        let accent = Rgb(10, 20, 30);
        assert_eq!(format_rgb(&accent), "rgb(10, 20, 30)");
    }

    #[test]
    fn debug_formats_compact_and_pretty() {
        let book = build_book(String::from("Tiny"), String::from("Kai"), 42);
        let compact = format!("{book:?}");
        let pretty = format!("{book:#?}");
        assert_eq!(
            compact,
            "Book { title: \"Tiny\", author: \"Kai\", pages: 42 }"
        );
        assert!(pretty.contains('\n'));
        assert!(pretty.contains("pages: 42,"));
    }
}
