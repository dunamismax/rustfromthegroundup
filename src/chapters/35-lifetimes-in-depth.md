# Lesson 35: Lifetimes in Depth

> **What you'll learn:** declaring lifetime parameters on structs that hold references, writing `impl<'a>` methods, separating independent lifetimes (`<'a, 'b>`), understanding `'static`, and reading lifetime errors including `E0106`.
>
> **Before you start:** [Lesson 16: Lifetimes: First Look](16-lifetimes-first-look.md), [Lesson 19: Structs](19-structs.md), and [Lesson 29: Generics](29-generics.md).

In [Lesson 16](16-lifetimes-first-look.md) you met lifetime annotations on
functions. In this lesson you go one step further: **structs that hold borrowed
references**, multiple independent lifetimes, and the `'static` lifetime.

## Owned Structs vs Borrowing Structs (`<'a>`)

When a struct owns `String` fields (`OwnedExcerpt`), creating it copies bytes
onto the heap and it lives independently of any source text. When you want a
zero-allocation view into an existing string, store `&str` slices and declare a
**lifetime parameter** `<'a>` on the struct:

```rust,noplayground
#[derive(Debug)]
struct Excerpt<'a> {
    heading: &'a str,
    body: &'a str,
}
```

`Excerpt<'a>` tells the borrow checker: "an instance of `Excerpt` cannot
outlive the borrowed data labeled `'a`." Inside `impl<'a> Excerpt<'a>`:

- `fn heading(&self) -> &str` uses method elision (the returned `&str` borrows
  from `&self`).
- `fn body_from_source(&self) -> &'a str` ties the returned `&str` directly to
  the source text `'a`, so the returned slice can even outlive the `Excerpt`
  struct itself!

## Independent Lifetimes (`<'a, 'b>`) and `'static`

- When a function takes two references but only returns a borrow of the first,
  give only the first parameter and return type `'a` (`fn keep_primary<'a>(primary:
  &'a str, _note: &str) -> &'a str`); `_note` gets its own independent lifetime
  so its borrow can end early.
- Inside angle brackets, lifetimes always come before type parameters:
  `fn tagged_longer<'a, T: std::fmt::Debug>(...)`.
- The **`'static` lifetime** means a reference stays valid for the entire
  program run -- every string literal has type `&'static str` because its bytes
  are baked into the binary. Treat compiler hints mentioning `'static` with
  care: most of the time you want an owned `String` or a regular `'a`, not
  `'static`.

## When the compiler says no

Storing a reference inside a struct without declaring a lifetime parameter fails
to compile:

```rust,noplayground
{{#include ../../lessons/35-lifetimes-in-depth/compile_fail/E0106-struct-missing-lifetime.rs}}
```

The compiler rejects this with error code
[`E0106`](https://doc.rust-lang.org/error_codes/E0106.html):

```text
{{#include ../../lessons/35-lifetimes-in-depth/compile_fail/E0106-struct-missing-lifetime.txt}}
```

Fix it either by declaring `struct Excerpt<'a> { text: &'a str }` so the borrow
checker tracks the source string's lifetime, or by storing an owned `String` if
the struct needs to outlive the string it was built from.

## Full Source

```rust,noplayground
{{#include ../../lessons/35-lifetimes-in-depth/src/main.rs}}
```

## Run It

```sh
cargo run -p l35-lifetimes-in-depth
```

You should see:

```text
Owned excerpt: Intro -> Lifetimes keep borrows valid.
Borrowed excerpt: Intro -> Lifetimes keep borrows valid.
Longer body line survives temporary &self: Lifetimes keep borrows valid.
Independent lifetimes ('a, 'b): outer text
Static banner: Rust From The Ground Up
Tagged longer: [tag="cmp"] borrowing
```

Run the lesson's tests with:

```sh
cargo test -p l35-lifetimes-in-depth
```

## Check Yourself

<!-- course:quiz 35-lifetimes-in-depth -->

## Try It Yourself

### Exercise 1: A Borrowing `LineView<'a>` Struct

Complete `LineView<'a>` so it borrows text without allocating:
- `LineView::new(number: usize, text: &'a str) -> Self`
- `trimmed(&self) -> &'a str`: return `self.text.trim()` tied to `'a`.
- `first_word(&self) -> &'a str`: return the first whitespace-separated
  word of `self.text` tied to `'a`, or `""` if `self.text` is blank.

<!-- course:exercise 35-lifetimes-in-depth/1-borrowing-struct -->

### Exercise 2: Independent Lifetimes and `'static`

Implement three lifetime-annotated functions:
- `first_only<'a>(primary: &'a str, _secondary: &str) -> &'a str`:
  return `primary` without tying its lifetime to `_secondary`.
- `default_status() -> &'static str`: return the static string literal
  `"ready"`.
- `non_empty_or<'a>(candidate: &'a str, fallback: &'a str) -> &'a str`:
  return `candidate.trim()` if it is non-empty, otherwise return `fallback`.

<!-- course:exercise 35-lifetimes-in-depth/2-multiple-lifetimes-and-static -->

### Exercise 3: Fix Missing Lifetime Parameter on a Struct (`E0106`)

This starter fails to compile with error `E0106` because `Quote` holds two
`&str` references without declaring a lifetime parameter `<'a>`. Run
`cargo check -p x35-3-e0106-fix-struct-lifetime`, read the error, and add
`<'a>` to `Quote<'a>` and `impl<'a> Quote<'a>` so it compiles cleanly.

<!-- course:exercise 35-lifetimes-in-depth/3-e0106-fix-struct-lifetime -->
