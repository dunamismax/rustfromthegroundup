# Lesson 16: Lifetimes: First Look

> **What you'll learn:** why a reference can never outlive the value it borrows (`E0597`), how lifetime annotations (`'a`) connect input and output references (`E0106`), how lifetime elision handles single-input functions automatically, and when to return an owned value instead of a reference.
>
> **Before you start:** [Lesson 14: Slices](14-slices.md) and [Lesson 15: Copy and Clone](15-copy-and-clone.md).

Every reference in Rust has a **lifetime**: the stretch of code during which
the compiler guarantees that reference points to valid, still-alive data. You
have been using lifetimes since Lesson 12 without writing them down; now you
will see how the borrow checker reasons about them and when it asks you to add
a `'a` label. (Lesson 35 revisits lifetimes in depth for structs holding
references.)

## Why a Reference Cannot Outlive Its Owner

If a reference survived past the end of its owner's scope, it would point at
freed memory -- a **dangling reference**. The borrow checker rejects that at
compile time:

```text
DANGEROUS (FORBIDDEN -- error E0597):
outer scope:  let r: &str;
              {                                  STACK          HEAP
                  let temp = String::from("hi"); | temp ------->| "hi" |
                  r = temp.as_str();             | r -> temp    +------+
              }  <-- `temp` is freed here!
              println!("{r}");  <-- DANGLING REFERENCE to freed heap memory!

SAFE (owner lives at least as long as every borrow):
|-------------------- owner (`outer`) is alive --------------------|
    |---------- borrow (`r = &outer`) is alive ----------|
```

## Lifetime Elision vs Explicit `'a` Annotations

In Lesson 14, `fn first_word(text: &str) -> &str` compiled without any `'a`.
Through **lifetime elision**, when a function takes a single input reference
and returns a reference, Rust automatically infers that the output borrows from
that single input (`fn trim_word<'a>(text: &'a str) -> &'a str`).

When a function takes **two** references and returns one, the compiler cannot
guess which input the return value may borrow from, so it asks for a **lifetime
annotation**:

```rust,noplayground
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() { left } else { right }
}
```

Writing `'a` never changes how long any value lives. It simply states a
contract: the returned slice stays valid for the **overlap** (the shorter) of
`left` and `right`:

```text
|------------------ outer ("long outer string") ------------------|
     |--------- inner ("tiny") ---------|
     |--- best = longer(&outer, &inner) ---|   <-- valid inside overlap!
```

And if a parameter can *never* be returned (like `_ignored` in `choose_first`),
leaving it off `'a` keeps the return value tied only to the parameter it
actually borrows from. Finally, whenever a function builds brand-new text,
return an owned `String` rather than a reference to a local variable.

## When the compiler says no

### Reference Outliving Its Owner (`E0597`)

Borrowing a `String` created inside an inner block and printing the reference
outside that block fails to compile:

```rust,noplayground
{{#include ../../lessons/16-lifetimes-first-look/compile_fail/E0597-dangling-reference.rs}}
```

The compiler rejects this with error code
[`E0597`](https://doc.rust-lang.org/error_codes/E0597.html):

```text
{{#include ../../lessons/16-lifetimes-first-look/compile_fail/E0597-dangling-reference.txt}}
```

Fix it by declaring `temp` in the outer scope so it lives at least as long as
`r`, or by moving the owned `String` out instead of borrowing it.

### Missing Lifetime Specifier (`E0106`)

Returning a `&str` from a function with two `&str` parameters without `<'a>`
fails to compile:

```rust,noplayground
{{#include ../../lessons/16-lifetimes-first-look/compile_fail/E0106-missing-lifetime.rs}}
```

The compiler rejects this with error code
[`E0106`](https://doc.rust-lang.org/error_codes/E0106.html):

```text
{{#include ../../lessons/16-lifetimes-first-look/compile_fail/E0106-missing-lifetime.txt}}
```

Fix it by declaring `<'a>` on `longer` and attaching `'a` to `left`, `right`,
and the return type.

## Full Source

```rust,noplayground
{{#include ../../lessons/16-lifetimes-first-look/src/main.rs}}
```

## Run It

```sh
cargo run -p l16-lifetimes-first-look
```

You should see:

```text
Elided lifetime trim_word: 'hello'
Longer of 'rust' and 'ownership': 'ownership'
Inside overlapping scopes, longer is: 'long outer string'
First non-empty choice: 'default-title'
Returned slice outlives inner temporary: 'outer survives'
Owned label returned safely: '[info] ready'
```

Run the lesson's tests with:

```sh
cargo test -p l16-lifetimes-first-look
```

## Check Yourself

<!-- course:quiz 16-lifetimes-first-look -->

## Try It Yourself

### Exercise 1: Connect Input and Output References With `'a`

Implement two functions using explicit lifetime annotations `<'a>`:
- `longer<'a>(a: &'a str, b: &'a str) -> &'a str`: return whichever slice
  has more bytes (`a` on a tie).
- `pick_non_empty<'a>(primary: &'a str, fallback: &'a str) -> &'a str`:
  trim `primary`; if the trimmed slice is not empty, return it; otherwise
  return `fallback`.

<!-- course:exercise 16-lifetimes-first-look/1-lifetime-annotations -->

### Exercise 2: Independent Lifetimes and Slice Lifetimes

Implement two functions:
- `keep_left<'a>(left: &'a str, _other: &str) -> &'a str`: return `left`
  so the returned reference is tied ONLY to `left` and can outlive `_other`.
- `longer_slice<'a>(a: &'a [i32], b: &'a [i32]) -> &'a [i32]`: return
  whichever integer slice has more elements (`a` on a tie).

<!-- course:exercise 16-lifetimes-first-look/2-independent-lifetimes -->

### Exercise 3: Fix Missing Lifetime Specifier (`E0106`)

This starter fails to compile with error `E0106` because `shorter` takes
two `&str` references and returns a `&str` without telling the compiler how
their lifetimes relate. Run
`cargo check -p x16-3-e0106-fix-missing-lifetime`, read the error, and add
the `<'a>` lifetime parameter to `shorter`.

<!-- course:exercise 16-lifetimes-first-look/3-e0106-fix-missing-lifetime -->
