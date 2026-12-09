# Lesson 27: Modules and Visibility

> **What you'll learn:** splitting a package across multiple files with `mod`, `pub`, and `use`, combining a library crate (`src/lib.rs`) with a binary crate (`src/main.rs`), how Cargo discovers every file, re-exporting with `pub use`, and understanding `E0603` and `E0616`.
>
> **Before you start:** [Lesson 19: Structs](19-structs.md), [Lesson 20: Methods](20-methods.md), and [Lesson 23: `Result` and Errors](23-result-and-errors.md).

Until now every lesson has lived in a single `src/main.rs` file. Real Rust
programs organize code into **modules** across multiple files and separate
reusable logic (a library crate) from the thin entry point (a binary crate).
(If you came from the C course, compare this with
[Lesson 31 of C From The Ground Up](https://cfromthegroundup.com/lessons/31-makefiles):
in C you split declarations into `.h` header files and wire `.c` files together
in a `Makefile`; in Rust there are no header files -- `mod` declares the module
tree and Cargo compiles every file automatically.)

## How Cargo Finds Every File in This Package

Look at the four files under `lessons/27-modules-and-visibility/src/`:

```text
lessons/27-modules-and-visibility/
├── Cargo.toml           package name: `l27-modules-and-visibility`
└── src/
    ├── lib.rs           library crate root (crate name: `l27_modules_and_visibility`)
    ├── catalog.rs       loaded by `pub mod catalog;` inside `src/lib.rs`
    ├── formatting.rs    loaded by `pub mod formatting;` inside `src/lib.rs`
    └── main.rs          binary crate root; imports from `l27_modules_and_visibility`
```

1. **Two crate roots by convention:** Cargo automatically treats `src/lib.rs`
   as the root of the **library crate** (converting hyphens in the package name
   to underscores: `l27_modules_and_visibility`) and `src/main.rs` as the root
   of the **binary crate**.
2. **`mod` loads sibling files:** Writing `pub mod catalog;` inside `src/lib.rs`
   tells `rustc` to look for `src/catalog.rs` (or `src/catalog/mod.rs`).
   Writing `pub mod formatting;` loads `src/formatting.rs` the same way. If a
   file is not declared with `mod`, the compiler ignores it.
3. **`main.rs` uses the library like any external caller:** `src/main.rs` does
   **not** write `mod catalog;` a second time. Instead it imports
   `use l27_modules_and_visibility::{Item, format_receipt};`, which guarantees
   `main.rs` respects the library's public API.

## Visibility, Paths, and `pub use`

Rust's **visibility** rule is simple: **everything is private by default**.

- Functions, structs, and modules are hidden from parent and sibling modules
  unless marked `pub`.
- **Struct fields** stay private even on a `pub struct`, so a module can protect
  invariants (such as `Item::new` requiring `quantity >= 1`) and expose
  read-only getters.
- **Enum variants** are the opposite: making an `enum` `pub` makes all of its
  variants public automatically.
- **Child modules** can always see private items in their ancestor modules
  through `super::` (which is how `#[cfg(test)] mod tests` tests private
  helpers).

Use `use` to shorten a **module path** (`crate::catalog::Item` starts at the
library crate root; `super::...` goes up one module). Writing `pub use` in
`src/lib.rs` creates a **re-export** so callers can import `Item` directly from
the crate root.

## When the compiler says no

### Calling a private function (`E0603`)

Trying to call a function that was not marked `pub` from outside its module
fails to compile:

```rust,noplayground
{{#include ../../lessons/27-modules-and-visibility/compile_fail/E0603-private-function.rs}}
```

The compiler rejects this with error code
[`E0603`](https://doc.rust-lang.org/error_codes/E0603.html):

```text
{{#include ../../lessons/27-modules-and-visibility/compile_fail/E0603-private-function.txt}}
```

Fix it by marking `pub fn apply_discount` inside `mod pricing`.

### Reading a private struct field (`E0616`)

Even though `catalog::Item` is `pub`, its `price_cents` field has no `pub`, so
reading `item.price_cents` from `main` fails to compile:

```rust,noplayground
{{#include ../../lessons/27-modules-and-visibility/compile_fail/E0616-private-field.rs}}
```

The compiler rejects this with error code
[`E0616`](https://doc.rust-lang.org/error_codes/E0616.html):

```text
{{#include ../../lessons/27-modules-and-visibility/compile_fail/E0616-private-field.txt}}
```

Fix it by calling the public getter `item.price_cents()` (or marking the field
`pub` if callers are meant to read and overwrite it freely).

## Full Source

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/27-modules-and-visibility/src/lib.rs}}
```

### `src/catalog.rs`

```rust,noplayground
{{#include ../../lessons/27-modules-and-visibility/src/catalog.rs}}
```

### `src/formatting.rs`

```rust,noplayground
{{#include ../../lessons/27-modules-and-visibility/src/formatting.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/27-modules-and-visibility/src/main.rs}}
```

## Run It

```sh
cargo run -p l27-modules-and-visibility
```

You should see:

```text
Receipt:
- Notebook x2 @ $4.50 = $9.00
- Pen x3 @ $1.25 = $3.75
Total: $12.75
```

Run both the library and submodule tests with:

```sh
cargo test -p l27-modules-and-visibility
```

## Check Yourself

<!-- course:quiz 27-modules-and-visibility -->

## Try It Yourself

### Exercise 1: Build a Module With Private Fields and a Re-export

Complete `pub mod inventory` below and keep `pub use inventory::StockItem;`
at the crate root:
- `StockItem` has a public `pub name: String` field and a private
  `count: u32` field.
- `StockItem::new(name: String, count: u32) -> Self` constructs a
  `StockItem`.
- `count(&self) -> u32` returns the private `count`.
- `add(&mut self, amount: u32)` adds `amount` to `count`.

<!-- course:exercise 27-modules-and-visibility/1-module-and-reexport -->

### Exercise 2: Fix Calling a Private Function in a Module (`E0603`)

This starter fails to compile with error `E0603` because `double` inside
`mod math` is private by default. Run
`cargo check -p x27-2-e0603-fix-private-item`, read the compiler error, and
mark `pub fn double` so `compute_double` can call it.

<!-- course:exercise 27-modules-and-visibility/2-e0603-fix-private-item -->

### Exercise 3: Fix Accessing a Private Struct Field (`E0616`)

This starter fails to compile with error `E0616` because `Badge::level` is
a private field inside `mod badges`, so `describe_badge` cannot read
`badge.level` directly. Run `cargo check -p x27-3-e0616-fix-private-field`,
read the error, and use the public getter `badge.level()` instead.

<!-- course:exercise 27-modules-and-visibility/3-e0616-fix-private-field -->
