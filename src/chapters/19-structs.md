# Lesson 19: Structs

> **What you'll learn:** defining named-field structs, field init shorthand, mutating fields and struct update syntax (`..other`), tuple structs for type safety, and printing structs with `#[derive(Debug)]` using `{:?}` and `{:#?}`.
>
> **Before you start:** [Lesson 8: Tuples and Arrays](08-tuples-and-arrays.md), [Lesson 11: Ownership and Moves](11-ownership-and-moves.md), and [Lesson 12: Borrowing](12-borrowing.md).

Tuples let you bundle a few values together, but `book.0` and `book.1` force
every reader to remember what each position means. A **struct** lets you create
your own named type where every piece of data -- called a **field** -- has both
a clear name and a fixed type. (If you came from the C course, compare this with
[Lesson 12 of C From The Ground Up](https://cfromthegroundup.com/lessons/12-structs):
Rust structs play the same data-grouping role, with ownership rules checked by
the compiler.)

## Named-Field Structs and Field Init Shorthand

You define a struct with the `struct` keyword and list each `name: Type` field:

```rust,noplayground
#[derive(Debug)]
struct Book {
    title: String,
    author: String,
    pages: u32,
}
```

When creating an instance, every field must be given a value. If a local
variable or parameter already has the exact same name as a field, **field init
shorthand** lets you omit the repeated name:

```rust,noplayground
fn build_book(title: String, author: String, pages: u32) -> Book {
    Book {
        title,
        author,
        pages,
    }
}
```

You read fields with dot notation (`book.title`). To pass a struct to a function
without moving ownership of its `String` fields, borrow it with `&Book`.

## Mutability and Struct Update Syntax

Rust does not let you mark individual struct fields as `mut`. Instead,
mutability belongs to the variable binding: `let mut book = ...` allows updating
any field (`book.pages = 350;`), whereas an immutable binding locks all fields.

When building a new struct that reuses most fields from an existing value,
**struct update syntax** (`..original`) fills in the remaining fields:

```rust,noplayground
Book {
    title: sequel_title,
    pages: sequel_pages,
    ..original
}
```

Ownership applies here just like everywhere else: `Copy` fields (such as `u32`)
are copied, while non-`Copy` fields (such as `author: String`) are **moved** out
of `original` into the new struct.

## Tuple Structs

A **tuple struct** names the type but leaves its fields unnamed, accessed with
`.0`, `.1`, and so on:

```rust,noplayground
#[derive(Debug)]
struct Kilometers(f64);

#[derive(Debug)]
struct Meters(f64);
```

Even though both wrap a single `f64`, `Kilometers` and `Meters` are distinct
types. The compiler rejects passing `Meters` to a function expecting
`&Kilometers`, catching unit mix-ups before your program ever runs.

## Printing Structs With `#[derive(Debug)]`

Plain `{}` formatting is reserved for user-facing text (`Display`, taught in
Lesson 37), so `println!("{book}")` does not compile by default. Attaching the
`#[derive(Debug)]` **attribute** asks the compiler to **derive** (generate)
developer-facing debug formatting automatically:

- `{sequel:?}` prints the struct on a single compact line.
- `{sequel:#?}` pretty-prints it across multiple indented lines.

## Full Source

```rust,noplayground
{{#include ../../lessons/19-structs/src/main.rs}}
```

## Run It

```sh
cargo run -p l19-structs
```

You should see:

```text
Book: Rust Systems by Ada Lovelace (320 pages)
Updated pages: 350
Sequel: Rust Systems II by Ada Lovelace (410 pages)
Distance: 12.5 km (12500.0 m)
Color: rgb(30, 144, 255)
Compact debug: Book { title: "Rust Systems II", author: "Ada Lovelace", pages: 410 }
Pretty debug:
Book {
    title: "Rust Systems II",
    author: "Ada Lovelace",
    pages: 410,
}
```

Run the lesson's tests with:

```sh
cargo test -p l19-structs
```

## Check Yourself

<!-- course:quiz 19-structs -->

## Try It Yourself

### Exercise 1: Build and Describe a Book Struct

Define a `Book` struct (already declared below) and implement two functions:
- `create_book(title: String, author: String, pages: u32) -> Book`: build
  and return a `Book` using field init shorthand.
- `book_summary(book: &Book) -> String`: borrow `book` and return
  `"{title} by {author} ({pages} pages)"`.

<!-- course:exercise 19-structs/1-book-record -->

### Exercise 2: Tuple Structs and Struct Update Syntax

Using the `Rgb` tuple struct and `Pixel` struct below, implement two
functions:
- `move_pixel(pixel: Pixel, new_x: i32, new_y: i32) -> Pixel`: return a new
  `Pixel` at `(new_x, new_y)` keeping the original `color` with struct
  update syntax (`..pixel`).
- `is_grayscale(color: &Rgb) -> bool`: return `true` when all three color
  channels (`.0`, `.1`, `.2`) are equal.

<!-- course:exercise 19-structs/2-tuple-structs-and-update -->

### Exercise 3: Compact and Pretty `Debug` Output

Using the `#[derive(Debug)]` `SensorReading` struct below, implement two
functions:
- `format_compact(reading: &SensorReading) -> String`: return the compact
  single-line debug representation (`{:?}`).
- `format_pretty(reading: &SensorReading) -> String`: return the
  multi-line pretty-printed debug representation (`{:#?}`).

<!-- course:exercise 19-structs/3-debug-formatting -->
