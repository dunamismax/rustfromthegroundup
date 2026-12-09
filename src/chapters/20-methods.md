# Lesson 20: Methods

> **What you'll learn:** attaching behavior to structs with `impl` blocks, choosing between `&self`, `&mut self`, and consuming `self` receivers, writing associated functions and `new` constructors by convention, and understanding `E0599`.
>
> **Before you start:** [Lesson 12: Borrowing](12-borrowing.md), [Lesson 13: Mutable References](13-mutable-references.md), and [Lesson 19: Structs](19-structs.md).

In Lesson 19 you wrote standalone functions that took a `&Book` parameter. When
a function belongs directly to a type, Rust lets you group it inside an `impl`
block for that type. Every function inside `impl WaterTank` is an **associated
function**: if it takes `self` (in any form) as its first parameter, it is a
**method** called with dot syntax (`tank.summary()`); if it does not take
`self`, you call it on the type name with `::` (`WaterTank::new(...)`).

## Associated Functions and Constructors

Rust has no dedicated `constructor` keyword. By convention, a **constructor** is
an associated function named `new` that returns `Self` (an alias for the type
named on the `impl` header):

```rust,noplayground
impl WaterTank {
    fn new(label: String, capacity_liters: u32) -> Self {
        Self {
            label,
            capacity_liters,
            current_liters: 0,
        }
    }
}
```

When a type has more than one meaningful starting state, add clearly named
constructors alongside `new` (such as `WaterTank::full`).

## The Three `self` Receivers

A method's first parameter -- its **receiver** -- obeys the exact ownership and
borrowing rules from Part 2:

- **`&self`** (short for `self: &Self`): borrows the value read-only. Most
  methods use `&self` so the caller can keep using the value afterward.
- **`&mut self`** (short for `self: &mut Self`): borrows the value mutably to
  update fields in place. Calling it requires a `mut` binding (`E0596`
  otherwise).
- **`self`** (short for `self: Self`): takes ownership by move, consuming the
  value. Ideal for transforming or retiring a value (like
  `into_decommissioned_label(self)`) because you can move fields out without
  cloning and the compiler prevents accidental use afterward (`E0382`).

When you call a method with dot syntax (`tank.summary()` or
`tank.add_water(70)`), Rust automatically adds `&` or `&mut` as needed to match
the receiver.

## When the compiler says no

Calling a non-method associated function with dot syntax on an instance fails
to compile:

```rust,noplayground
{{#include ../../lessons/20-methods/compile_fail/E0599-associated-fn-as-method.rs}}
```

The compiler rejects this with error code
[`E0599`](https://doc.rust-lang.org/error_codes/E0599.html):

```text
{{#include ../../lessons/20-methods/compile_fail/E0599-associated-fn-as-method.txt}}
```

Because `new` takes no `self`, it is an associated function on the type
`WaterTank`, not a method on a `tank` value. Call `WaterTank::new(50)` with `::`
instead. (You also see `E0599` whenever you misspell a method name or call a
method that does not exist on that type.)

## Full Source

```rust,noplayground
{{#include ../../lessons/20-methods/src/main.rs}}
```

## Run It

```sh
cargo run -p l20-methods
```

You should see:

```text
Initial: Main Tank [0/100 L] (0%)
Added 70 L -> Main Tank [70/100 L] (70%)
Added 30 L (capped) -> Main Tank [100/100 L] (100%)
Drained 25 L -> Main Tank [75/100 L] (75%)
Main Tank has more than Reserve Tank: true
Retired: Main Tank (decommissioned at 75 L)
```

Run the lesson's tests with:

```sh
cargo test -p l20-methods
```

## Check Yourself

<!-- course:quiz 20-methods -->

## Try It Yourself

### Exercise 1: Implement a `Counter` With Methods

Complete the `impl Counter` block below:
- `Counter::new(start: i32) -> Self`: construct a `Counter` initialized to
  `start`.
- `value(&self) -> i32`: return the current count without modifying it.
- `increment(&mut self)`: add `1` to the count.
- `add(&mut self, delta: i32)`: add `delta` (which may be negative) to the
  count.

<!-- course:exercise 20-methods/1-counter-methods -->

### Exercise 2: Mutating and Consuming Methods on `DraftNote`

Complete `impl DraftNote` below:
- `DraftNote::new(title: String) -> Self`: start a draft with `title` and
  an empty `body`.
- `append(&mut self, text: &str)`: append `text` to `body` (if `body` is
  not empty, insert a single space `' '` before `text`).
- `char_count(&self) -> usize`: return the number of Unicode characters in
  `body`.
- `publish(self) -> String`: consume the draft and return
  `format!("{}: {}", self.title, self.body)`.

<!-- course:exercise 20-methods/2-consuming-draft -->

### Exercise 3: Fix Calling an Associated Function With Dot Syntax (`E0599`)

This starter fails to compile with error `E0599` because `Score::zero()` is
an associated function (it takes no `self`), so calling `current.zero()`
with dot syntax is rejected. Run `cargo check -p x20-3-e0599-fix-method-call`,
read the compiler error, and call `Score::zero()` with `::` instead.

<!-- course:exercise 20-methods/3-e0599-fix-method-call -->
