# Lesson 7: Strings

> **What you'll learn:** the difference between `&str` and `String`, building growable text with `String::from`, `push_str`, `push`, and `format!`, how UTF-8 encodes characters into 1 to 4 bytes, why `.len()` counts bytes while `.chars().count()` counts characters, and why Rust forbids `s[0]`.
>
> **Before you start:** [Lessons 1-6](06-reading-input.md).

Text looks simple until you meet accented letters, non-Latin scripts, or emoji.
In Lesson 6 you created a `String::new()` buffer for reading input without
stopping to ask why Rust has both `"hello"` (`&str`) and `String`. This lesson
unpacks both types and shows why Rust takes UTF-8 seriously from day one. (If
you came from the C course, compare this with
[Lesson 11 of C From The Ground Up](https://cfromthegroundup.com/lessons/11-strings):
Rust strings carry their byte length instead of a `\0` terminator and guarantee
valid UTF-8 everywhere.)

## `&str` vs `String`

Rust has two string types you will use every day:

- **`&str` (string slice):** a borrowed, read-only view into UTF-8 text. Every
  string literal such as `"Rust"` has type `&str`. Its bytes are baked into the
  program and cannot be grown.
- **`String`:** an owned, growable, mutable string buffer in memory. (Part 2
  explains ownership and borrowing in detail.)

A practical rule of thumb: functions that only *read* text usually accept
`&str`, while functions that *construct* new text return `String`.

## Building Strings

You can create an owned `String` with `String::new()` (empty) or
`String::from("...")` (starting from a `&str`), then grow it with **concatenation**:

- `.push_str(&str)` appends a string slice.
- `.push(char)` appends a single `char`.

```rust,noplayground
let mut badge = String::new();
badge.push('[');
badge.push_str(name);
badge.push_str(" | ");
badge.push_str(role);
badge.push(']');
```

When you want to assemble text and numbers into a brand-new `String` without
mutating an existing one, use `format!`:

```rust,noplayground
let progress = format!("{name}: {lessons_done} lessons complete");
```

## UTF-8 Bytes vs Unicode Characters

Every Rust string is guaranteed to be valid **UTF-8**, an encoding that stores
each **Unicode scalar value** (one `char`) as 1 to 4 **bytes** (`u8`):

| Text | `.len()` (UTF-8 bytes) | `.chars().count()` (characters) |
| --- | --- | --- |
| `"Rust"` | `4` | `4` |
| `"café"` | `5` | `4` (`'é'` takes 2 bytes) |
| `"🎵"` | `4` | `1` (`'🎵'` takes 4 bytes) |

Because characters vary in width, `.len()` always reports **bytes**, not
characters. Use `.chars()` to inspect Unicode scalar values and `.bytes()` when
you specifically want the raw UTF-8 bytes.

## When the compiler says no

Trying to index a `String` or `&str` with an integer fails to compile:

```rust,noplayground
{{#include ../../lessons/07-strings/compile_fail/E0277-index-string.rs}}
```

The compiler rejects this with error code
[`E0277`](https://doc.rust-lang.org/error_codes/E0277.html):

```text
{{#include ../../lessons/07-strings/compile_fail/E0277-index-string.txt}}
```

Rust refuses `word[0]` so you can never accidentally slice through the middle of
a multi-byte UTF-8 character or hide an `O(n)` scan behind fast-looking bracket
syntax. Fix it by iterating with `for ch in word.chars()`, inspecting raw bytes
with `word.bytes()`, or calling a method such as `word.starts_with('c')`.

## Full Source

```rust,noplayground
{{#include ../../lessons/07-strings/src/main.rs}}
```

## Run It

```sh
cargo run -p l07-strings
```

You should see:

```text
Hello, Rust!
Badge: [Ada | learner]
Ada: 7 lessons complete
'Rust': 4 bytes, 4 chars
'café': 5 bytes, 4 chars
'🎵': 4 bytes, 1 chars
UTF-8 bytes of 'café': 99 97 102 195 169
Count of 's' in 'Mississippi': 4
Does 'Mississippi' start with 'M'? true
```

Run the lesson's tests with:

```sh
cargo test -p l07-strings
```

## Check Yourself

<!-- course:quiz 07-strings -->

## Try It Yourself

### Exercise 1: Build a Greeting

Implement `build_greeting`: return a `String` containing `"Hello, <name>!"`
when `excited` is `true`, or `"Hello, <name>."` when `excited` is `false`.
Use `format!` or build a `String` with `push_str` and `push`.

<!-- course:exercise 07-strings/1-build-greeting -->

### Exercise 2: Bytes vs Characters

Implement two functions:
- `extra_utf8_bytes(text: &str) -> usize`: return how many more UTF-8 bytes
  `text` uses than Unicode characters (`text.len() - text.chars().count()`).
- `count_vowels(text: &str) -> usize`: walk `text.chars()` and count how
  many characters are ASCII vowels (`'a'`, `'e'`, `'i'`, `'o'`, `'u'`,
  lowercase or uppercase).

<!-- course:exercise 07-strings/2-utf8-metrics -->

### Exercise 3: Fix String Indexing (`E0277`)

This starter fails to compile with error `E0277` because Rust does not
allow integer indexing on `String` or `&str`. Run
`cargo check -p x07-3-e0277-fix-string-index`, read the compiler message,
and replace `word[0] == expected` with `word.starts_with(expected)`.

<!-- course:exercise 07-strings/3-e0277-fix-string-index -->
