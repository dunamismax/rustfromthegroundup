# Lesson 30: Traits

> **What you'll learn:** defining shared behavior with traits, implementing traits for custom structs, default method implementations, constraining generics with trait bounds and `where` clauses, `impl Trait` parameters and return types, and why a missing trait implementation fails with `E0277`.
>
> **Before you start:** [Lesson 20: Methods](20-methods.md) and [Lesson 29: Generics](29-generics.md).

In [Lesson 29](29-generics.md), generic functions like `swap_pair<T>` could
only move or borrow `T` -- they could not call methods on `T` because the
compiler had no guarantee what methods `T` supported. **Traits** solve that by
describing shared behavior that any type can implement.

## Concrete Functions First, Then a Shared Trait

Start from two concrete structs (`Article` and `Video`) with their own separate
formatting functions:

```rust,noplayground
fn format_article_concrete(article: &Article) -> String {
    format!("{} by {}", article.title, article.author)
}

fn format_video_concrete(video: &Video) -> String {
    format!("{} ({}m)", video.title, video.minutes)
}
```

To write ONE function that formats either type, define a **trait**:

```rust,noplayground
trait Summary {
    fn headline(&self) -> String;

    fn badge(&self) -> String {
        format!("[Summary] {}", self.headline())
    }
}
```

- `headline(&self) -> String` is a required method: every `impl Summary for
  Type` must provide it.
- `badge(&self) -> String` is a **default method**: it already has a body, so a
  type like `Article` inherits it automatically, while a type like `Video` can
  override it with a custom implementation.

## Trait Bounds, `impl Trait`, and `where` Clauses

A **trait bound** tells the compiler that a generic type parameter must
implement one or more traits:

- **Shorthand:** `fn format_card_line(item: &impl Summary) -> String` accepts a
  reference to any type that implements `Summary`.
- **Generic bound:** `fn join_same_kind_headlines<T: Summary>(first: &T, second:
  &T) -> String` requires both parameters to share the **same** concrete type
  `T`.
- **Multiple bounds and `where` clauses:** combine bounds with `+` and move long
  bounds into a `where` clause after the return type:

```rust,noplayground
fn debug_and_headline<T>(item: &T) -> String
where
    T: Summary + std::fmt::Debug,
{
    format!("{item:?} => {}", item.headline())
}
```

- **Returning `impl Trait`:** `fn starter_article() -> impl Summary` returns a
  single concrete type hidden behind the trait. Every return path must still
  produce the same concrete type (for mixing different types at runtime, see
  [Lesson 31: Trait Objects](31-trait-objects.md)).

## When the compiler says no

Passing a type that does not implement a required trait fails at compile time:

```rust,noplayground
{{#include ../../lessons/30-traits/compile_fail/E0277-missing-trait-bound.rs}}
```

The compiler rejects this with error code
[`E0277`](https://doc.rust-lang.org/error_codes/E0277.html):

```text
{{#include ../../lessons/30-traits/compile_fail/E0277-missing-trait-bound.txt}}
```

`print_badge` promises to work on any `T: Summary`, and `PlainNote` has no
`impl Summary for PlainNote` block. Implement `Summary` for `PlainNote` (and
read `E0277` errors from the top: the compiler names both the missing trait and
the concrete type that needs it).

## Full Source

```rust,noplayground
{{#include ../../lessons/30-traits/src/main.rs}}
```

## Run It

```sh
cargo run -p l30-traits
```

You should see:

```text
Concrete article: Rust Basics by Ada
Concrete video: Ownership in 10 Minutes (12m)
Article badge (default): [Summary] Rust Basics by Ada (850 words)
Video badge (overridden): [Video | 12m] Ownership in 10 Minutes -- host: Grace
Card line: -> [Summary] Rust Basics by Ada (850 words)
Card line: -> [Video | 12m] Ownership in 10 Minutes -- host: Grace
Same-type pair: Rust Basics by Ada (850 words) | Traits Explained by Lin (1100 words)
Debug summary: Video { title: "Ownership in 10 Minutes", host: "Grace", minutes: 12 } => Ownership in 10 Minutes -- host: Grace
Returned impl Summary: [Summary] Quick Start by Team (300 words)
```

Run the lesson's tests with:

```sh
cargo test -p l30-traits
```

## Check Yourself

<!-- course:quiz 30-traits -->

## Try It Yourself

### Exercise 1: Defining a Trait With a Default Method

Complete the `Measurable` trait and implement it for `Rectangle` and
`Square`:
- `Measurable::area(&self) -> f64` (required method).
- `Measurable::label(&self) -> String` (default method) returning
  `format!("area = {:.1}", self.area())`.
- `Rectangle` implements `area()` (`width * height`) and inherits the
  default `label()`.
- `Square` implements `area()` (`side * side`) AND overrides `label()` to
  return `format!("square ({:.1}x{:.1}) = {:.1}", self.side, self.side, self.area())`.

<!-- course:exercise 30-traits/1-define-and-implement-trait -->

### Exercise 2: Trait Bounds, `impl Trait`, and `where` Clauses

Implement three generic helper functions over the `Describable` trait:
- `banner(item: &impl Describable) -> String`: return
  `format!("*** {} ***", item.describe())`.
- `pair_report<T: Describable>(first: &T, second: &T) -> String`: return
  `format!("{} + {}", first.describe(), second.describe())`.
- `inspect<T>(item: &T) -> String where T: Describable + std::fmt::Debug`:
  return `format!("{item:?} -> {}", item.describe())`.

<!-- course:exercise 30-traits/2-trait-bounds-and-where -->

### Exercise 3: Fix a Missing Trait Implementation (`E0277`)

This starter fails to compile with error `E0277` because `Note` does not
implement the `Card` trait required by `render_card`. Run
`cargo check -p x30-3-e0277-fix-missing-bound`, read the compiler error,
and implement `Card` for `Note` so `render_card` compiles cleanly.

<!-- course:exercise 30-traits/3-e0277-fix-missing-bound -->
