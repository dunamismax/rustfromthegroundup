# Lesson 31: Trait Objects

> **What you'll learn:** storing mixed concrete types behind `&dyn Trait` and `Box<dyn Trait>`, static dispatch versus dynamic dispatch through vtables, choosing between generics, enums, and trait objects, and why non-dyn-compatible traits fail with `E0038`.
>
> **Before you start:** [Lesson 14: Slices](14-slices.md), [Lesson 21: Enums and `match`](21-enums-and-match.md), and [Lesson 30: Traits](30-traits.md).

Generics with trait bounds ([Lesson 30](30-traits.md)) use **static dispatch**:
the compiler monomorphizes a separate copy for each concrete type at compile
time. That is zero-cost, but it has one limit: a single `Vec<T>` can hold only
one concrete type `T`, and `-> impl Trait` can return only one concrete type.
When you need to mix different implementing types at runtime, Rust provides
**trait objects**.

## `&dyn Trait`, `Box<dyn Trait>`, and Vtables

A **trait object** (`dyn Drawable`) stands for "some type that implements
`Drawable`, chosen at runtime." Because `Button` and `Label` can have different
sizes in memory, a trait object always lives behind a pointer:

- `&dyn Drawable` borrows any value implementing `Drawable` (zero heap
  allocation).
- `Box<dyn Drawable>` owns a value stored on the heap with `Box::new(...)`
  ([Lesson 36: Smart Pointers](36-smart-pointers.md) covers `Box` and other
  smart pointers in full).

Both `&dyn Drawable` and `Box<dyn Drawable>` are two-word fat pointers pairing a
data pointer with a pointer to the type's **vtable** (virtual method table):

```text
+---------------+---------------+
|   data_ptr    |  vtable_ptr   |
+-------+-------+-------+-------+
        |               |
        v               v
  [Button data]   [Button's vtable: drop, size, align, render()]
```

When you call `widget.render()`, the program follows `vtable_ptr` to find the
right function at runtime -- **dynamic dispatch**. That lets a single
`Vec<Box<dyn Drawable>>` hold both `Button` and `Label`, and lets `make_widget`
return `Box::new(Button { ... })` in one branch and `Box::new(Label { ... })` in
another.

## Static Dispatch vs Dynamic Dispatch vs Enums

Choose the simplest tool that fits:

1. **Generics / `impl Trait` (static dispatch):** default choice -- fastest,
   inlineable, no heap allocation.
2. **Enums ([Lesson 21](21-enums-and-match.md)):** best when you know the
   complete, closed set of types up front -- no heap allocation and exhaustive
   `match` checking.
3. **Trait objects (`&dyn Trait` / `Box<dyn Trait>`):** best when callers can
   plug in new types implementing the trait and you need mixed collections or
   runtime-selected return types.

## When the compiler says no

Not every trait can be used as `dyn Trait`. A trait is **dyn compatible** only
if the compiler can build a fixed vtable for it. Methods that return `Self` by
value (or introduce generic type parameters) cannot go into a vtable:

```rust,noplayground
{{#include ../../lessons/31-trait-objects/compile_fail/E0038-not-dyn-compatible.rs}}
```

The compiler rejects this with error code
[`E0038`](https://doc.rust-lang.org/error_codes/E0038.html):

```text
{{#include ../../lessons/31-trait-objects/compile_fail/E0038-not-dyn-compatible.txt}}
```

Fix it either by returning `Box<dyn CloneableItem>` instead of `Self` (so the
return size is a fixed two-word fat pointer) or by switching to static dispatch
(`<T: CloneableItem>`).

## Full Source

```rust,noplayground
{{#include ../../lessons/31-trait-objects/src/main.rs}}
```

## Run It

```sh
cargo run -p l31-trait-objects
```

You should see:

```text
Concrete button: [Save]
Concrete label: Status: ready
Static dispatch: [Save] / Status: ready
Dynamic dispatch (&dyn): [Save] / Status: ready
Mixed screen:
  - [Submit]
  - Welcome!
  - [Cancel]
Factory widget: Notice: saved
```

Run the lesson's tests with:

```sh
cargo test -p l31-trait-objects
```

## Check Yourself

<!-- course:quiz 31-trait-objects -->

## Try It Yourself

### Exercise 1: Mixed Collections With `Box<dyn Printable>`

Implement `Printable` for `Heading` and `Bullet`, plus two helper functions:
- `Heading::format_line(&self)` returns `format!("# {}", self.text)`.
- `Bullet::format_line(&self)` returns `format!("- {}", self.text)`.
- `make_item(is_heading: bool, text: &str) -> Box<dyn Printable>`: return a
  boxed `Heading` when `is_heading` is `true`, or a boxed `Bullet` otherwise.
- `render_all(items: &[Box<dyn Printable>]) -> Vec<String>`: format every
  item in order and collect the lines into a `Vec<String>`.

<!-- course:exercise 31-trait-objects/1-heterogeneous-vec -->

### Exercise 2: Borrowed Trait Objects (`&dyn Priced`)

Implement two functions that accept a slice of borrowed trait objects
(`&[&dyn Priced]`) without allocating on the heap:
- `total_cents(items: &[&dyn Priced]) -> u32`: return the sum of
  `item.price_cents()` for all items (`0` for an empty slice).
- `most_expensive_cents(items: &[&dyn Priced]) -> Option<u32>`: return the
  largest `price_cents()` value, or `None` if `items` is empty.

<!-- course:exercise 31-trait-objects/2-borrowed-trait-object -->

### Exercise 3: Make a Trait Dyn Compatible (`E0038`)

This starter fails to compile with error `E0038` because `Widget::duplicate`
returns `Self` by value, which prevents Rust from building a `dyn Widget`
vtable. Run `cargo check -p x31-3-e0038-fix-dyn-compatible`, read the error,
and change `duplicate(&self)` on both the trait and `Chip` to return
`Box<dyn Widget>` so `clone_first` compiles cleanly.

<!-- course:exercise 31-trait-objects/3-e0038-fix-dyn-compatible -->
