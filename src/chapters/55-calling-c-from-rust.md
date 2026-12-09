# Lesson 55: Calling C from Rust

> **What you'll learn:** calling C functions via Rust's Foreign Function Interface (`unsafe extern "C"`), compiling a C source file portably with a Cargo `build.rs` build script and the `cc` crate, sharing structs with `#[repr(C)]`, converting strings safely with `CString` and `CStr`, and avoiding cross-allocator bugs with an RAII `Drop` guard.
>
> **Before you start:** [Setting Up](../setup.md) (for your platform's C compiler), [Lesson 17: Drop and Cleanup](17-drop-and-cleanup.md), and [Lesson 54: Unsafe Rust](54-unsafe-rust.md).

Systems programmers rarely start in a vacuum: operating systems, compression
libraries, cryptography engines, and databases expose C APIs. Rust talks to C
through its **FFI** (Foreign Function Interface) with zero runtime wrapper
overhead, speaking the exact C **ABI** (Application Binary Interface) on
Linux, macOS, and Windows.

## Compiling C Code Portably with `build.rs` and `cc`

Rather than asking learners to run `gcc`, `clang`, or MSVC `cl.exe` by hand
with different flags on every operating system, Cargo runs a **build script**
(`build.rs`) before compiling your crate. Inside `build.rs`, this lesson uses
the [`cc`](https://docs.rs/cc) crate (pinned in `[workspace.dependencies]`):

- `cc::Build` locates your platform's native C compiler (`gcc`/`clang` on
  Linux, `clang` on macOS, MSVC `cl.exe` on Windows), compiles
  `c_src/stats.c` with target-appropriate flags, archives it into a static
  library (`c_stats`), and prints the linker flags Cargo needs automatically.
- `println!("cargo::rerun-if-changed=...")` tells Cargo to re-run `build.rs`
  whenever `c_src/stats.h` or `c_src/stats.c` changes.

## `unsafe extern "C"` and `#[repr(C)]`

In Rust 2024 edition, foreign declarations live inside an `unsafe extern "C"`
block because `rustc` cannot parse C headers to confirm that your declared
parameter types and return types match `c_src/stats.h`.

Any struct passed across the C boundary must carry `#[repr(C)]` (**C
representation**) so `rustc` keeps its fields in declaration order with C's
alignment rules instead of reordering them.

## Strings Across FFI: `CString` and `CStr`

Rust strings (`&str` / `String`) store a pointer + byte length and may contain
`\0` bytes anywhere. C strings end at the first **NUL terminator** (`\0`):

- **`CString::new(text)`** allocates a NUL-terminated buffer to hand to C and
  returns `Err(NulError)` if `text` contains an interior `\0` byte.
- **`&CStr`** borrows a NUL-terminated C string (`CStr::from_ptr` for a raw C
  pointer inside `unsafe`, or `CStr::from_bytes_with_nul` /
  `CStr::from_bytes_until_nul` safely from a byte slice) and validates UTF-8
  with `.to_str()`.

## Who Frees What?

The golden rule of FFI memory ownership is simple: **whichever allocator
allocated a buffer must be the one to free it.** Passing a pointer returned by
C's `malloc` to Rust's allocator (or vice versa) causes undefined behavior and
crashes -- especially on Windows, where Rust and C runtimes can use separate
heaps.

When `c_repeat_greeting` returns a `malloc`-allocated `char *`, our safe
wrapper immediately places it inside `COwnedString`, a tiny RAII struct whose
`Drop` implementation calls `c_free_string(self.ptr)`. Even if UTF-8
validation fails or a function returns early, C always frees what C allocated.

## Full Source

### `lessons/55-calling-c-from-rust/c_src/stats.h`

```c
{{#include ../../lessons/55-calling-c-from-rust/c_src/stats.h}}
```

### `lessons/55-calling-c-from-rust/c_src/stats.c`

```c
{{#include ../../lessons/55-calling-c-from-rust/c_src/stats.c}}
```

### `lessons/55-calling-c-from-rust/build.rs`

```rust,noplayground
{{#include ../../lessons/55-calling-c-from-rust/build.rs}}
```

### `lessons/55-calling-c-from-rust/src/main.rs`

```rust,noplayground
{{#include ../../lessons/55-calling-c-from-rust/src/main.rs}}
```

## Run It

```sh
cargo run -p l55-calling-c-from-rust
```

You should see:

```text
C weighted sum of [10, 20, 30]: 140
C summary of [10, 20, 30]: count = 3, sum = 60
C count of 'r' in "rust-interop": 2
Interior NUL rejected cleanly: true
C-allocated greeting (freed by C): "Hello, Ada! Hello, Ada!"
Decoded C bytes with CStr: NUL-terminated
```

Run the lesson's tests with:

```sh
cargo test -p l55-calling-c-from-rust
```

## Check Yourself

<!-- course:quiz 55-calling-c-from-rust -->

## Try It Yourself

### Exercise 1: `CString` and `CStr` Conversion

Implement `encode_c_bytes` using `std::ffi::CString::new` so it returns the
NUL-terminated byte vector (`into_bytes_with_nul`) or an `Err` when `text`
contains an interior `\0` byte. Then implement `decode_first_c_str` using
`std::ffi::CStr::from_bytes_until_nul` so it reads up to the first `\0`
byte and returns the decoded UTF-8 `String` (or an `Err` if no `\0` exists
or the bytes before `\0` are not valid UTF-8).

<!-- course:exercise 55-calling-c-from-rust/1-cstring-roundtrip -->

### Exercise 2: Calling a C Slice Function

This package's `build.rs` compiles `c_src/clamp.c`, which exports
`size_t c_clamp_slice(int32_t *values, size_t len, int32_t lo, int32_t hi)`.
Declare `c_clamp_slice` inside an `unsafe extern "C"` block and implement
the safe wrapper `clamp_all` so it returns `Err` when `lo > hi`, calls
`c_clamp_slice` with a `// SAFETY:` comment otherwise, and returns the
number of clamped elements.

<!-- course:exercise 55-calling-c-from-rust/2-call-c-clamp -->

### Exercise 3: RAII Ownership for a C-Allocated String

`c_src/upper.c` exports `char *c_ascii_upper_copy(const char *input)` (which
returns a `malloc`-allocated uppercase copy) and
`void c_release_buffer(char *ptr)` (which calls `free`). Implement
`ascii_upper_via_c` so it converts `input` with `CString::new`, calls
`c_ascii_upper_copy`, wraps the returned pointer in a `Drop` guard that
frees it via `c_release_buffer`, copies the text into a Rust `String`, and
returns `Err` if `input` contains an interior NUL byte.

<!-- course:exercise 55-calling-c-from-rust/3-c-owned-buffer -->
