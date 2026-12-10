# Rust From The Ground Up

A free, progressive Rust course built from small, readable, runnable programs.
Every program is compiled and tested in CI on Linux, macOS, and Windows with
warnings and Clippy lints treated as errors.

This course is the sister project to
[C From The Ground Up](https://cfromthegroundup.com), though you do not need any
experience with C (or with programming at all) to start here.

> **All 64 lessons across all eight parts are written and verified** (with
> 192 self-checking exercises, 256 compiler-verified quiz questions, and 30
> checked compiler-error examples). Follow website and release progress in
> [BUILD.md](https://github.com/dunamismax/rustfromthegroundup/blob/main/BUILD.md).

## How This Course Works

Every lesson follows the same structure:

1. **Prose overview:** plain-English explanations of the concepts introduced in
   this lesson, never relying on features from later lessons.
2. **When the compiler says no:** deliberate compiler-error examples whose real
   error messages are captured from the pinned Rust compiler and verified on
   every build.
3. **Full source:** a complete, runnable Rust program whose comments teach line
   by line. The source files under `lessons/` are the single source of truth;
   this book embeds them directly.
4. **Run It:** one `cargo run` command that works identically on Linux, macOS,
   and Windows, plus the output you should see.
5. **Check Yourself:** a short quiz whose answers come directly from compiling
   and running each snippet.
6. **Try It Yourself:** three self-checking exercises with a `cargo test`
   command and a worked solution for each.

## The Eight Parts

1. **Part 1: First Steps** — `rustup`, Cargo, variables, types, functions,
   control flow, reading input, strings, tuples, arrays, and a times-table quiz
   project.
2. **Part 2: Ownership** — the stack and the heap, moves, borrowing, mutable
   references, slices, `Copy` and `Clone`, first look at lifetimes, `Drop`, and
   a text statistics tool.
3. **Part 3: Modeling Data** — structs, methods, enums, `match`, `Option`,
   `Result` and `?`, vectors, hash maps, patterns, modules, and a contact book.
4. **Part 4: Abstraction** — generics, traits, trait objects, closures,
   iterators and adapters, lifetimes in depth, smart pointers, standard traits,
   and an expression calculator.
5. **Part 5: Building Programs** — testing, custom error types, command-line
   arguments, files and I/O, serialization, building your own `grep`, text
   parsing, and a to-do CLI app.
6. **Part 6: Fearless Concurrency** — threads, channels, shared state, `Send`
   and `Sync`, async/await, async networking, and a multi-client chat server.
7. **Part 7: Under the Hood** — `unsafe` Rust, calling C from Rust and Rust
   from C, declarative macros, and memory layout and performance.
8. **Part 8: The Toolsmith Path** — Clippy and `rustfmt`, debugging,
   benchmarking and profiling, Miri and undefined behavior, fuzzing and
   property testing, and a persistent key-value store capstone.

## Quick Start

Follow the [Setting Up](setup.md) guide to install Rust with `rustup`, clone
the repository, and run your first lesson:

```sh
git clone https://github.com/dunamismax/rustfromthegroundup.git
cd rustfromthegroundup
cargo run -p l01-hello-world
```

Then head straight into [Lesson 1: Hello, World!](chapters/01-hello-world.md).

## License and Independence

All code and prose in this course are released under the
[MIT License](https://github.com/dunamismax/rustfromthegroundup/blob/main/LICENSE).

Rust and the Rust logo are trademarks of the Rust Foundation. Rust From The
Ground Up is an independent project and is not affiliated with or endorsed by
the Rust Foundation or the Rust Project.
