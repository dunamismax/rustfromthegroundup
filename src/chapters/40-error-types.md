# Lesson 40: Error Types

> **What you'll learn:** designing custom error enums with `Display`, `std::error::Error`, `source()`, and `From` for `?`; combining heterogeneous errors with `Box<dyn Error>`; how `crates.io`, `Cargo.toml` dependencies, `Cargo.lock`, and `docs.rs` work; and using `thiserror` (for libraries) alongside `anyhow` (for applications).
>
> **Before you start:** [Lesson 23: Result and Errors](23-result-and-errors.md), [Lesson 31: Trait Objects](31-trait-objects.md), and [Lesson 37: Standard Traits](37-standard-traits.md).

Up to Lesson 39, every program in this course used only Rust's standard library
and returned `Result<T, String>` or small hand-written error enums. Now we make
two big leaps: designing idiomatic Rust error types with proper causal chains,
and adding our first external crates from the Rust ecosystem.

## Custom Error Enums by Hand

A `Result<T, String>` is easy to print, but callers cannot reliably branch on
what failed without brittle substring checks. A custom error enum gives each
failure mode its own variant and wires into three standard-library traits:

1. **`fmt::Display`:** formats the human-readable error message.
2. **`std::error::Error`:** marks the type as a standard error and optionally
   overrides `source(&self) -> Option<&(dyn Error + 'static)>` to point at an
   underlying **source error** (such as `ParseIntError`).
3. **`From<InnerError>`:** allows the `?` operator to convert an inner error
   automatically into your enum variant:

```rust,noplayground
impl From<ParseIntError> for ManualPortError {
    fn from(err: ParseIntError) -> Self {
        Self::InvalidNumber(err)
    }
}
```

When you only need to combine several different error types quickly and callers
do not need to `match` on variants, `Result<T, Box<dyn std::error::Error>>`
accepts any `Error` via `?` by boxing it into a trait object (Lesson 31).

## Your First External Crates: `crates.io`, `Cargo.toml`, `Cargo.lock`, and `docs.rs`

Before we reach for `thiserror` and `anyhow`, understand the four pieces of
Rust's package ecosystem:

- **[crates.io](https://crates.io):** the Rust community's official package
  registry where open-source library crates are published.
- **`Cargo.toml` `[dependencies]`:** lists the crates your package depends on.
  In a single crate you write `thiserror = "2.0"` (allowing compatible minor
  updates) or pin an exact version like `thiserror = "=2.0.21"`. In a Cargo
  workspace like this course, versions are pinned once in the root
  `[workspace.dependencies]` and inherited with `thiserror.workspace = true`.
- **`Cargo.lock`:** Cargo's **lockfile**, recording the exact version and
  cryptographic checksum of every direct and transitive dependency. Applications
  and workspaces commit `Cargo.lock` to Git and pass `--locked` in CI so every
  developer and build machine compiles identical code.
- **[docs.rs](https://docs.rs):** builds and hosts searchable API documentation
  automatically for every version of every crate published on crates.io. When
  adopting a new crate, start at `https://docs.rs/<crate-name>` (for example
  `https://docs.rs/thiserror` or `https://docs.rs/anyhow`): read the top-level
  overview first, then inspect traits, derive attributes, and examples.

## `thiserror` for Libraries, `anyhow` for Applications

Writing `Display`, `Error::source`, and `From` by hand works well for one small
enum, but grows repetitive across a real codebase. Two tiny, ubiquitous crates
eliminate that boilerplate without hiding how Rust errors work:

- **`thiserror`** provides `#[derive(thiserror::Error)]` plus `#[error("...")]`,
  `#[from]`, and `#[source]` attributes. At compile time it generates the exact
  same `Display`, `std::error::Error`, and `From` implementations you just
  wrote by hand -- with zero runtime overhead and no `thiserror` types exposed
  in your public API. Use it in **library code** where callers want to `match`
  on concrete error variants.
- **`anyhow`** provides a flexible boxed error type (`anyhow::Error`) and a
  convenient alias `anyhow::Result<T>` (`Result<T, anyhow::Error>`). Calling
  `.with_context(|| format!("..."))` wraps any `std::error::Error` with
  high-level context explaining *what your program was trying to do* while
  keeping the full `.source()` chain intact, and `bail!("...")` returns an
  ad-hoc error cleanly. Use it in **application code** (`main`, CLI tools,
  top-level scripts).

## Full Source

```rust,noplayground
{{#include ../../lessons/40-error-types/src/main.rs}}
```

## Run It

```sh
cargo run -p l40-error-types
```

You should see:

```text
=== 1. Manual Error enum + Display + Error + From ===
manual ok: port 8080
manual err: invalid port number: invalid digit found in string
  caused by: invalid digit found in string

=== 2. Box<dyn Error> for heterogeneous errors ===
boxed err: port 0 must be between 1 and 65535

=== 3. thiserror: typed library errors without boilerplate ===
thiserror ok: ServerConfig { host: "127.0.0.1", port: 8080 }
thiserror err: invalid port 'abc' for key 'port'
  caused by: invalid digit found in string

=== 4. anyhow: rich context chains for applications ===
anyhow chain: failed to load server config from 'prod.cfg': invalid port '99999' for key 'port': number too large to fit in target type
```

## Check Yourself

<!-- course:quiz 40-error-types -->

## Try It Yourself

### Exercise 1: Hand-Written Error Enum

Complete `PortError` and `parse_port(raw: Option<&str>) -> Result<u16, PortError>`:
- Implement `fmt::Display`, `std::error::Error` (returning `Some(err)` from
  `source()` for `PortError::Parse(err)` and `None` otherwise), and
  `From<ParseIntError>` for `PortError`.
- Return `Err(PortError::Missing)` when `raw` is `None` or trims to empty.
- Parse the trimmed string as `u16` using `?`.
- Return `Err(PortError::Zero)` if the parsed port is `0`.

<!-- course:exercise 40-error-types/1-manual-error-enum -->

### Exercise 2: Structured Library Errors with `thiserror`

Implement `parse_positive_setting(key: &str, raw: Option<&str>) -> Result<u32, SettingError>`:
- Return `SettingError::Missing(key.to_string())` when `raw` is `None` or blank.
- Parse the trimmed value as `u32`, mapping any `ParseIntError` into
  `SettingError::InvalidInt { key, source }` (with `#[source]` wired by `thiserror`).
- Return `SettingError::MustBePositive(key.to_string())` when the value is `0`.

<!-- course:exercise 40-error-types/2-thiserror-config -->

### Exercise 3: Application Context Chains with `anyhow`

Implement `total_timeout_ms(text: &str) -> anyhow::Result<u64>`:
- Read `retries=<u64>` and `delay_ms=<u64>` lines from `text` (ignoring
  blank lines and `#` comments).
- If either key is missing, fail with a clear message naming the missing key
  (using `anyhow::Context::context` on `Option`).
- Parse each value as `u64`, attaching `.with_context(...)` naming the key
  when parsing fails.
- If `retries == 0`, fail using `anyhow::bail!("retries must be at least 1")`.
- Return `retries.checked_mul(delay_ms)` with a clear error on overflow.

<!-- course:exercise 40-error-types/3-anyhow-context -->
