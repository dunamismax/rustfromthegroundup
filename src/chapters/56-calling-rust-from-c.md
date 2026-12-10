# Lesson 56: Calling Rust from C

> **What you'll learn:** exporting C-callable Rust functions with `#[unsafe(no_mangle)] pub extern "C" fn`, building a Rust `staticlib`, guarding FFI entry points with null checks and a `catch_unwind` panic boundary, pairing `CString::into_raw` with a Rust free function, and compiling and linking a real C program against Rust on Linux, macOS, and Windows.
>
> **Before you start:** [Setting Up](../setup.md) and [Lesson 55: Calling C from Rust](55-calling-c-from-rust.md).

In Lesson 55 Rust called into C. In this lesson you go the other direction:
you build a Rust library that a C program compiles and links against just like
any ordinary C archive. (If you came from the C course, compare this with
[Lesson 31 (Makefiles)](https://cfromthegroundup.com/lessons/31-makefiles) and
[Lesson 32 (Linking External Libraries)](https://cfromthegroundup.com/lessons/32-linking-external-libraries)
of C From The Ground Up: your C compiler links Rust's `.a` or `.lib` archive
the exact same way it links any other external library.)

## Exporting Symbols: `#[unsafe(no_mangle)]` and `extern "C"`

Normally `rustc` applies **name mangling** -- adding crate hashes and module
paths to symbol names so two crates can both define a function named `parse`
without colliding at link time. C linkers expect plain, unmangled names:

- **`#[unsafe(no_mangle)]`** (the required Rust 2024 syntax) preserves the
  exact symbol name (`rust_add_checked`, `rust_text_metrics`, etc.). It is
  marked `unsafe` because accidentally exporting two identical unmangled names
  in one program causes undefined linker behavior.
- **`pub extern "C" fn`** emits the function with the C ABI calling convention
  instead of Rust's internal ABI.
- **`crate-type = ["rlib", "staticlib"]`** in `Cargo.toml` tells Cargo to
  produce both a Rust `rlib` (so Rust code and unit tests can import it) and a
  **static library** (`libl56_calling_rust_from_c.a` on Linux/macOS,
  `l56_calling_rust_from_c.lib` on Windows MSVC) for C linkers.

## Defensive FFI Boundaries: Null Checks, Status Codes, and Panic Boundaries

C has no `Option`, no `Result`, and no concept of Rust unwinding:

1. **Always check pointers for NULL** before dereferencing them, returning a
   documented error status code (such as `-1`) or `NULL`.
2. **Never let a Rust panic unwind into C.** Wrapping FFI entry points in a
   **panic boundary** (`std::panic::catch_unwind`) catches unexpected panics
   and translates them into an integer error code (`-3`) instead of aborting
   the host C application.
3. **Symmetric memory ownership.** When `rust_format_badge` allocates a C
   string with `CString::into_raw()`, it transfers ownership to the C caller.
   The C caller must **never** call C's `free()` on it; instead it passes the
   pointer back to `rust_free_string`, which reclaims and drops it with
   `CString::from_raw()`.

## Linking a C Program Against the Rust `staticlib`

`tests/c_host_link.rs` proves the whole end-to-end flow automatically on
Linux, macOS, and Windows (MSVC):

1. Compiles `src/lib.rs` with `rustc --crate-type staticlib --print native-static-libs`
   to build the archive and learn which OS system libraries the C linker needs.
2. Compiles `c_host/main.c` with your native C compiler (`gcc`, `clang`, or
   MSVC `cl.exe /MD`), linking the Rust static library and platform libraries.
3. Runs the resulting C executable and verifies every line of output.

## Full Source

### `lessons/56-calling-rust-from-c/include/rust_metrics.h`

```c
{{#include ../../lessons/56-calling-rust-from-c/include/rust_metrics.h}}
```

### `lessons/56-calling-rust-from-c/src/lib.rs`

```rust,noplayground
{{#include ../../lessons/56-calling-rust-from-c/src/lib.rs}}
```

### `lessons/56-calling-rust-from-c/c_host/main.c`

```c
{{#include ../../lessons/56-calling-rust-from-c/c_host/main.c}}
```

### `lessons/56-calling-rust-from-c/src/main.rs`

```rust,noplayground
{{#include ../../lessons/56-calling-rust-from-c/src/main.rs}}
```

### `lessons/56-calling-rust-from-c/tests/c_host_link.rs`

```rust,noplayground
{{#include ../../lessons/56-calling-rust-from-c/tests/c_host_link.rs}}
```

## Run It

Run the Rust demo binary:

```sh
cargo run -p l56-calling-rust-from-c
```

You should see:

```text
rust_add_checked(19, 23): status = 0, sum = 42
rust_add_checked(i64::MAX, 1): status = -2 (overflow caught)
rust_text_metrics: status = 0, bytes = 26, words = 5, lines = 2
rust_format_badge: "[L7] Ada" (freed by rust_free_string)
```

Run both the Rust FFI unit tests and the real C-host compilation/linking test
(and check every exported `extern "C"` function under Miri):

```sh
cargo test -p l56-calling-rust-from-c
cargo +nightly-2026-12-06 miri test -p l56-calling-rust-from-c
```

## Check Yourself

<!-- course:quiz 56-calling-rust-from-c -->

## Try It Yourself

### Exercise 1: Exporting Checked Arithmetic to C

Implement `rust_sub_checked` with `#[unsafe(no_mangle)]` and `extern "C"`
so it computes `a.checked_sub(b)`. Return `-1` if `out` is null, `-2` on
overflow (without writing to `out`), or write the difference to `*out`
inside an `unsafe` block with a `// SAFETY:` comment and return `0`.

<!-- course:exercise 56-calling-rust-from-c/1-export-checked-sub -->

### Exercise 2: Exporting a UTF-8 Character Counter to C

Implement `rust_char_count` so it checks whether `text` or `out` is null
(returning `-1`), reads `text` with `CStr::from_ptr`, validates UTF-8
(returning `-2` if invalid), writes the number of Unicode scalar values
(`s.chars().count()`) to `*out`, and returns `0`. Guard the body with
`std::panic::catch_unwind` (returning `-3` if a panic occurs).

<!-- course:exercise 56-calling-rust-from-c/2-export-string-len -->

### Exercise 3: Paired Rust Allocation and Free Across FFI

Implement `rust_join_pair` so it takes two NUL-terminated UTF-8 C strings
`left` and `right`, formats `"{left}:{right}"`, and returns a newly
allocated C string via `CString::into_raw()` (or null if either pointer is
null or invalid UTF-8). Implement `rust_drop_pair` so it reclaims and frees
a non-null pointer with `CString::from_raw` and treats null as a safe no-op.

<!-- course:exercise 56-calling-rust-from-c/3-export-alloc-free -->
