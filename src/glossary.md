# Glossary

Every new term introduced in UPPERCASE in a lesson is defined here, alongside
the lesson where it first appears.

## A

- **ABI** ([Lesson 55](chapters/55-calling-c-from-rust.md)): "Application
  Binary Interface" -- the low-level calling convention and memory-layout rules
  (such as `extern "C"` and `#[repr(C)]`) that allow code compiled by different
  languages or compilers to call one another.
- **Abstract syntax tree** ([Lesson 38](chapters/38-expression-calculator.md)):
  A tree representation (often built with recursive enums and `Box<Expr>`) of
  the nested grammatical structure of an expression or program.
- **Aliasing** ([Lesson 62](chapters/62-miri-and-undefined-behavior.md)): Two
  pointers or references pointing to overlapping memory at the same time;
  having two active `&mut T` references (or writing through a raw pointer
  invalidated by a newer `&mut`) is undefined behavior.
- **Alignment** ([Lesson 58](chapters/58-memory-layout-and-performance.md)):
  The byte boundary (`std::mem::align_of::<T>()`, always a power of two) at
  which values of type `T` must be stored in memory for fast, valid CPU access.
- **Allocation** ([Lesson 10](chapters/10-stack-and-heap.md)): Requesting a
  block of memory on the heap at runtime (such as when a `String` stores its
  first bytes or grows beyond its current capacity).
- **ANSI escape code** ([Lesson 44](chapters/44-build-your-own-grep.md)): A
  special character sequence starting with `\x1b[` (such as `\x1b[1;31m` for
  bold red and `\x1b[0m` to reset) that terminals interpret to style text.
- **Append-only log** ([Lesson 64](chapters/64-capstone-key-value-store.md)): A
  storage file where every write (`SET` or `DEL`) is appended sequentially to
  the end instead of mutating older records in place, simplifying durability
  and crash recovery.
- **Arc** ([Lesson 49](chapters/49-shared-state.md)): "Atomically Reference
  Counted" (`std::sync::Arc<T>`), the thread-safe smart pointer for sharing
  ownership of a heap value across threads (`E0277` if you use `Rc<T>` instead).
- **Argument** ([Lesson 4](chapters/04-functions-and-expressions.md)): A
  concrete value passed into a function call for one of its parameters (such as
  `6` and `4` in `area(6, 4)`).
- **Array** ([Lesson 8](chapters/08-tuples-and-arrays.md)): A fixed-size
  sequence of elements that all share the same type, written `[T; N]` (such as
  `[i32; 5]`).
- **Assertion** ([Lesson 39](chapters/39-testing.md)): A runtime check
  (`assert!`, `assert_eq!`, `assert_ne!`) that panics with a diagnostic diff if
  an expected condition does not hold.
- **Associated function** ([Lesson 20](chapters/20-methods.md)): Any function
  defined inside an `impl` block for a type; those without `self` are called
  with `Type::name(...)`.
- **Associated type** ([Lesson 33](chapters/33-iterators.md)): A placeholder
  type declared inside a trait (such as `type Item;` in `Iterator`) and fixed
  to one concrete type by each `impl Trait for Type` block.
- **Async runtime** ([Lesson 51](chapters/51-async-basics.md)): An executor
  and I/O driver (such as `tokio`) that polls `Future`s and multiplexes many
  async tasks onto a small pool of OS threads.
- **At-binding** ([Lesson 26](chapters/26-patterns-in-depth.md)): Writing
  `name @ pattern` in a pattern so the compiler checks that a value matches
  `pattern` while simultaneously binding that value to `name`.
- **Atomic** ([Lesson 49](chapters/49-shared-state.md)): A lock-free primitive
  type in `std::sync::atomic` (such as `AtomicUsize` or `AtomicBool`) that
  performs thread-safe updates using hardware atomic instructions and an
  explicit memory `Ordering`.
- **Attribute** ([Lesson 19](chapters/19-structs.md)): Metadata written in
  `#[...]` (or `#![...]`) attached to a Rust item or crate to instruct the
  compiler, such as `#[derive(Debug)]` or `#[test]`.
- **Auto trait** ([Lesson 50](chapters/50-send-and-sync.md)): A compiler-derived
  marker trait (such as `Send` or `Sync`) automatically implemented for a
  struct or enum whenever all of its fields implement it.

## B

- **Backtrace** ([Lesson 60](chapters/60-debugging.md)): A snapshot of the
  active function call stack (enabled on panics with `RUST_BACKTRACE=1` or
  captured on demand with `std::backtrace::Backtrace`) showing how execution
  reached a failure.
- **Blanket implementation** ([Lesson 37](chapters/37-standard-traits.md)): A
  generic trait implementation that applies to every type satisfying a bound
  (for example, the standard library implements `ToString` for every
  `T: Display`, and `Into<U>` for every `T` when `U: From<T>`).
- **Block** ([Lesson 4](chapters/04-functions-and-expressions.md)): A sequence
  of code inside curly braces (`{ ... }`) that forms a scope and evaluates to
  its final expression when there is no trailing semicolon.
- **Boolean** ([Lesson 3](chapters/03-numbers-and-types.md)): The `bool` type,
  holding either `true` or `false`.
- **Borrow checker** ([Lesson 13](chapters/13-mutable-references.md)): The part
  of the Rust compiler that verifies all borrowing rules at compile time (many
  shared readers OR one mutable writer, and no reference outliving its owner).
- **Borrowing** ([Lesson 12](chapters/12-borrowing.md)): Creating a reference
  (`&T`) to a value so another binding or function can read it temporarily
  while the original variable keeps ownership.
- **Bounded channel** ([Lesson 48](chapters/48-channels.md)): A fixed-capacity
  channel (`std::sync::mpsc::sync_channel(bound)`) whose `send()` blocks once
  the buffer is full, applying backpressure to fast producers.
- **Bounds check** ([Lesson 8](chapters/08-tuples-and-arrays.md)): Rust's
  automatic runtime check that an array index is less than `array.len()`,
  panicking immediately on out-of-bounds access instead of reading invalid
  memory.
- **Branch** ([Lesson 5](chapters/05-control-flow.md)): One mutually exclusive
  path in an `if` / `else if` / `else` expression.
- **Breakpoint** ([Lesson 60](chapters/60-debugging.md)): A marker set inside
  a debugger (`b function_name` or `b file:line`) that pauses execution so you
  can inspect local variables and step line by line.
- **Broadcast channel** ([Lesson 53](chapters/53-chat-server.md)): A
  multi-producer, multi-consumer channel (`tokio::sync::broadcast`) where every
  subscribed receiver receives a clone of every message sent after subscribing.
- **Buffer** ([Lesson 6](chapters/06-reading-input.md)): A mutable container
  (such as `String::new()`) that holds data read from input.
- **Buffered I/O** ([Lesson 42](chapters/42-files-and-io.md)): Wrapping a
  `Read` or `Write` handle in `BufReader` or `BufWriter` so small reads and
  writes are batched in memory instead of making one OS system call per piece.
- **Build script** ([Lesson 55](chapters/55-calling-c-from-rust.md)): A
  `build.rs` program at the root of a Cargo package that Cargo compiles and
  runs before building the crate (used with the `cc` crate to compile C code).
- **Byte** ([Lesson 7](chapters/07-strings.md)): An 8-bit unit of data (`u8`),
  holding a whole number from `0` to `255`. UTF-8 encodes text as a sequence of
  bytes.

## C

- **C representation** ([Lesson 55](chapters/55-calling-c-from-rust.md)): The
  `#[repr(C)]` attribute on a Rust struct or enum that guarantees C-compatible
  field ordering and alignment across an FFI boundary.

- **Capacity** ([Lesson 10](chapters/10-stack-and-heap.md)): The total number
  of bytes currently allocated in a `String`'s heap buffer (`s.capacity()`),
  always greater than or equal to its length (`s.len()`).
- **Capture** ([Lesson 32](chapters/32-closures.md)): A closure grabbing a
  variable from its surrounding scope by shared reference (`&T`), mutable
  reference (`&mut T`), or move (`T`).
- **Cargo** ([Lesson 1](chapters/01-hello-world.md)): Rust's official build
  tool and package manager. Commands like `cargo run` and `cargo test` compile
  your code, run it, and check its tests.
- **Cast** ([Lesson 3](chapters/03-numbers-and-types.md)): An explicit
  conversion from one primitive type to another using `as` (such as
  `whole as f64`).
- **Channel** ([Lesson 48](chapters/48-channels.md)): A typed one-way pipe
  (`Sender<T>` and `Receiver<T>`) that moves owned values safely from one
  thread to another.
- **Character** ([Lesson 3](chapters/03-numbers-and-types.md)): A `char`
  written in single quotes (such as `'A'`), storing one 4-byte Unicode scalar
  value.
- **Checksum** ([Lesson 64](chapters/64-capstone-key-value-store.md)): A small
  deterministic digest (such as CRC-32) stored alongside a record so readers
  can detect accidental corruption or bit flips.
- **Clone** ([Lesson 15](chapters/15-copy-and-clone.md)): An explicit
  `.clone()` call that duplicates a value, including allocating a fresh heap
  buffer for heap-owning types like `String`.
- **Closure** ([Lesson 32](chapters/32-closures.md)): An anonymous inline
  function (`|params| body`) that can capture variables from its surrounding
  scope and implements `Fn`, `FnMut`, and/or `FnOnce`.
- **Command-line flag** ([Lesson 41](chapters/41-command-line-arguments.md)): A
  named option passed to a program on the command line (such as `-r 3`,
  `--repeat 3`, or `--numbered`).
- **Comment** ([Lesson 1](chapters/01-hello-world.md)): Notes written inside
  source code for human readers that the compiler ignores (`//` for a line
  comment, `//!` at the top of a file for module documentation).
- **Compaction** ([Lesson 64](chapters/64-capstone-key-value-store.md)):
  Rewriting an append-only log into a fresh file containing only currently live
  keys so overwritten values and delete tombstones stop consuming disk space.
- **Compiler** ([Lesson 1](chapters/01-hello-world.md)): The program (`rustc`
  in Rust) that reads your human-readable source code, checks it for errors,
  and translates it into machine code your computer can execute.
- **Concatenation** ([Lesson 7](chapters/07-strings.md)): Joining pieces of
  text together into a `String`, using methods such as `push_str` and `push` or
  the `format!` macro.
- **Condition** ([Lesson 5](chapters/05-control-flow.md)): A `bool` expression
  tested by `if` or `while` to choose a branch or decide whether to keep
  repeating.
- **Constant** ([Lesson 2](chapters/02-variables-and-mutability.md)): A named
  compile-time value declared with `const` and an explicit type, never mutable,
  named in `SCREAMING_SNAKE_CASE`.
- **Constructor** ([Lesson 20](chapters/20-methods.md)): An associated function
  (named `new` by convention) inside an `impl` block that builds and returns an
  instance of `Self`.
- **Consuming adapter** ([Lesson 34](chapters/34-iterator-adapters.md)): An
  `Iterator` method (such as `collect`, `fold`, `sum`, or `count`) that drives
  `.next()` to completion and consumes the iterator to produce a final value.
- **Cooperative scheduling** ([Lesson 51](chapters/51-async-basics.md)): The
  scheduling model used by async runtimes where tasks yield control voluntarily
  at `.await` points instead of being preempted by the OS kernel.
- **Copy** ([Lesson 15](chapters/15-copy-and-clone.md)): Automatic, cheap
  bitwise duplication on the stack for types with no heap ownership (numbers,
  `bool`, `char`, `&T`, and tuples/arrays containing only `Copy` types), leaving
  the original variable valid.
- **Copy-on-write** ([Lesson 58](chapters/58-memory-layout-and-performance.md)):
  A smart-pointer enum (`std::borrow::Cow<'a, T>`) that holds either a
  zero-allocation borrowed view (`Cow::Borrowed`) or an owned value
  (`Cow::Owned`), allocating only when mutation is actually needed.
- **Crash recovery** ([Lesson 64](chapters/64-capstone-key-value-store.md)):
  Replaying a persistent log on startup and cleanly truncating any incomplete
  torn write left at the tail when a prior process exited abruptly.
- **Crate** ([Lesson 1](chapters/01-hello-world.md)): A single unit of Rust
  code that the compiler compiles at once — either a binary crate (an
  executable program) or a library crate (reusable code used by other crates).
- **Crates.io** ([Lesson 40](chapters/40-error-types.md)): The official Rust
  community package registry (`https://crates.io`) where open-source library
  crates are published and downloaded by Cargo.
- **CRC-32** ([Lesson 64](chapters/64-capstone-key-value-store.md)): A 32-bit
  Cyclic Redundancy Check checksum (IEEE 802.3 polynomial `0xEDB8_8320`) widely
  used in storage engines and archive formats to detect corrupted records.

## D

- **Dangling pointer** ([Lesson 62](chapters/62-miri-and-undefined-behavior.md)):
  A raw pointer whose target stack variable or heap allocation has already been
  dropped or freed; dereferencing it is undefined behavior.
- **Dangling reference** ([Lesson 16](chapters/16-lifetimes-first-look.md)): A
  reference pointing at memory whose owner has already been freed; Rust's
  borrow checker prevents dangling references at compile time (`E0597`).
- **Dead-code elimination** ([Lesson 61](chapters/61-benchmarking-and-profiling.md)):
  An LLVM optimization that removes computations whose results are never
  observed; prevented in benchmarks with `std::hint::black_box`.
- **Deadlock** ([Lesson 49](chapters/49-shared-state.md)): A runtime stall in
  which two or more threads wait forever for locks held by one another; avoided
  by keeping lock scopes short and acquiring multiple locks in a consistent
  order.
- **Debugger** ([Lesson 60](chapters/60-debugging.md)): An interactive tool
  (such as `rust-lldb` or `rust-gdb`) that runs a compiled binary with debug
  symbols so you can set breakpoints, step through code, and inspect memory.
- **Declarative macro** ([Lesson 57](chapters/57-declarative-macros.md)): A
  pattern-matching macro defined with `macro_rules!` that matches Rust syntax
  fragments and expands into Rust code at compile time.
- **Deep copy** ([Lesson 15](chapters/15-copy-and-clone.md)): Duplicating both
  a value's stack header and the heap memory it points to (as `String::clone()`
  does), creating two completely independent owners.
- **Default method** ([Lesson 30](chapters/30-traits.md)): A method inside a
  `trait` definition that already provides a body; implementing types inherit
  it automatically or may override it.
- **Dereference** ([Lesson 13](chapters/13-mutable-references.md)): Following a
  reference with `*` (such as `*score += bonus`) to read or overwrite the
  underlying value it points to.
- **Derive** ([Lesson 19](chapters/19-structs.md)): Asking the compiler via
  `#[derive(...)]` to automatically generate a standard implementation (such as
  `Debug`) for a struct or enum.
- **Deserialization** ([Lesson 43](chapters/43-serialization.md)): Parsing
  serialized text or bytes (such as JSON via `serde_json`) back into strongly
  typed Rust structs and enums.
- **Destructuring** ([Lesson 8](chapters/08-tuples-and-arrays.md)): Unpacking
  the pieces of a compound value (such as a tuple) into separate variables in a
  single `let` binding, e.g. `let (x, y) = point;`.
- **Directory traversal** ([Lesson 44](chapters/44-build-your-own-grep.md)):
  Walking a directory and its nested subdirectories using `std::fs::read_dir`
  to discover files recursively.
- **Doc test** ([Lesson 39](chapters/39-testing.md)): A Rust code block inside
  a `///` documentation comment that `cargo test` compiles and executes against
  your library crate's public API so examples stay accurate.
- **Docs.rs** ([Lesson 40](chapters/40-error-types.md)): The automated
  documentation host (`https://docs.rs`) that builds and publishes API docs
  for every crate released on crates.io.
- **Double free** ([Lesson 11](chapters/11-ownership-and-moves.md)): A memory
  corruption bug where two owners attempt to free the same heap allocation
  twice; Rust prevents it at compile time through move semantics.
- **Drop** ([Lesson 17](chapters/17-drop-and-cleanup.md)): Rust's automatic
  cleanup step run when an owner goes out of scope (in reverse order of
  declaration), freeing heap memory and releasing other resources without
  manual `free()` calls.
- **Dyn compatible** ([Lesson 31](chapters/31-trait-objects.md)): A property of
  a trait whose methods can be dispatched through a vtable (no methods returning
  `Self` by value or declaring generic type parameters), allowing `dyn Trait`
  (`E0038`).
- **Dynamic dispatch** ([Lesson 31](chapters/31-trait-objects.md)): Choosing
  which concrete trait method implementation to call at runtime by looking up
  its address in a trait object's vtable.

## E

- **Entry API** ([Lesson 25](chapters/25-hash-maps.md)): `HashMap::entry(key)`
  paired with methods like `.or_insert(default)` to inspect, initialize, or
  mutate a map entry in a single lookup.
- **Enum** ([Lesson 21](chapters/21-enums-and-match.md)): A custom type that
  holds exactly one of a fixed set of named variants, each of which may carry
  its own data.
- **EOF** ([Lesson 6](chapters/06-reading-input.md)): "End of File" -- the
  signal (`Ok(0)` bytes read from `read_line`) indicating that no more input
  will arrive.
- **Ephemeral port** ([Lesson 52](chapters/52-async-networking.md)): An unused
  local TCP/UDP port chosen automatically by the operating system when binding
  port `0` (such as `127.0.0.1:0`), preventing port collisions in tests.
- **Error chain** ([Lesson 40](chapters/40-error-types.md)): The linked sequence
  of errors from a high-level context error down through each `.source()` to
  the underlying root cause.
- **Error propagation** ([Lesson 23](chapters/23-result-and-errors.md)):
  Passing an `Err` value up to a function's caller rather than handling it
  locally, usually with the `?` operator.
- **Escape sequence** ([Lesson 45](chapters/45-parsing-text-formats.md)): A
  two-character code starting with a backslash inside a quoted string (such as
  `\"`, `\\`, `\n`, or `\t`) representing a special character.
- **Exhaustiveness** ([Lesson 21](chapters/21-enums-and-match.md)): The
  compiler's requirement that a `match` expression cover every possible variant
  or value of the matched type (`E0004` when any case is missing).
- **Exit code** ([Lesson 41](chapters/41-command-line-arguments.md)): The
  integer status a program returns to the operating system when it terminates
  (`0` for success; non-zero for errors or invalid usage).
- **Expect attribute** ([Lesson 59](chapters/59-clippy-and-rustfmt.md)): The
  `#[expect(lint_name, reason = "...")]` attribute that permits a specific lint
  on an item while warning automatically if that lint ever stops firing.
- **Expression** ([Lesson 4](chapters/04-functions-and-expressions.md)): A
  piece of code that evaluates to a value (such as `2 + 3`, a function call, or
  a `{ ... }` block ending without a semicolon).

## F

- **Fat pointer** ([Lesson 14](chapters/14-slices.md)): A two-word reference
  (such as `&str` or `&[T]`) that stores both a memory address (`ptr`) and a
  length (`len`).
- **Feature flag** ([Lesson 41](chapters/41-command-line-arguments.md)): An
  optional capability declared by a crate in `Cargo.toml` and enabled by
  dependents with `features = ["..."]` (such as `clap`'s `derive` feature).
- **FFI** ([Lesson 55](chapters/55-calling-c-from-rust.md)): "Foreign Function
  Interface" -- Rust's mechanism (`extern "C"`, `CString`, `CStr`) for calling
  functions written in another language (usually C) or exposing Rust functions
  to it.
- **Field** ([Lesson 19](chapters/19-structs.md)): One named piece of data
  inside a `struct`, accessed with dot notation (`book.title`).
- **Field init shorthand** ([Lesson 19](chapters/19-structs.md)): Writing just
  `title` instead of `title: title` when initializing a struct field from a
  variable or parameter with the same name.
- **Flamegraph** ([Lesson 61](chapters/61-benchmarking-and-profiling.md)): A
  stacked visual chart generated from profiler samples (`cargo flamegraph`)
  where bar width shows the fraction of total CPU time spent in each function
  and its callees.
- **Floating-point** ([Lesson 3](chapters/03-numbers-and-types.md)): A number
  with a fractional part, stored as `f32` or `f64` (default).
- **Flush** ([Lesson 42](chapters/42-files-and-io.md)): Forcing any bytes
  sitting in a `BufWriter`'s memory buffer out to the underlying file or stream
  via `.flush()?` so write errors are caught immediately.
- **Formatter** ([Lesson 59](chapters/59-clippy-and-rustfmt.md)): An automated
  source-code styling tool (`rustfmt`, invoked via `cargo fmt` and configured
  in `rustfmt.toml`) that rewrites whitespace and line breaks consistently.
- **Fragment specifier** ([Lesson 57](chapters/57-declarative-macros.md)): The
  syntax kind attached to a `macro_rules!` metavariable (such as `$e:expr`,
  `$name:ident`, `$t:ty`, `$lit:literal`, or `$tt:tt`).
- **Framing** ([Lesson 52](chapters/52-async-networking.md)): Defining message
  boundaries (such as newline-terminated lines or length prefixes) on top of a
  continuous byte stream like TCP.
- **Function** ([Lesson 1](chapters/01-hello-world.md)): A named, reusable
  block of code introduced with `fn`. Every runnable Rust program starts
  executing in its `main` function.
- **Future** ([Lesson 51](chapters/51-async-basics.md)): A lazy state machine
  implementing `std::future::Future` (produced by `async fn` or `async {}`)
  that performs no work until polled via `.await` or an async runtime.
- **Fuzz target** ([Lesson 63](chapters/63-fuzzing-and-property-tests.md)): A
  small harness function (defined with `fuzz_target!(|data: &[u8]| { ... })`)
  that feeds arbitrary byte slices from a fuzzer into a parser or decoder.
- **Fuzzing** ([Lesson 63](chapters/63-fuzzing-and-property-tests.md)):
  Automated, coverage-guided testing (`cargo-fuzz` + `libFuzzer`) that mutates
  raw byte inputs to reach new code paths and uncover panics or invariant
  violations.

## G

- **Generic** ([Lesson 29](chapters/29-generics.md)): A function, struct,
  enum, or `impl` block parameterized over one or more placeholder type
  parameters (such as `<T>`) so one definition works for many concrete types.
- **Graceful shutdown** ([Lesson 52](chapters/52-async-networking.md)):
  Coordinating a server's exit (e.g. via `tokio::sync::watch`) so it stops
  accepting new connections and waits for active handlers to finish cleanly.

## H

- **Hash map** ([Lesson 25](chapters/25-hash-maps.md)): A heap-allocated
  key-value collection (`std::collections::HashMap<K, V>`) that provides fast
  lookup by key with randomized iteration order.
- **Heap** ([Lesson 10](chapters/10-stack-and-heap.md)): A flexible region of
  memory used for values whose size can grow or is unknown at compile time
  (such as a `String`'s text bytes).
- **Hot spot** ([Lesson 61](chapters/61-benchmarking-and-profiling.md)): A
  small function or loop where a profiler shows the program spends a large
  share of its total CPU time.

## I

- **If let** ([Lesson 22](chapters/22-option.md)): Shorthand control flow
  (`if let Pattern = value { ... }`) that runs a block only when a single
  pattern matches, avoiding boilerplate `match` arms.
- **Immutable** ([Lesson 2](chapters/02-variables-and-mutability.md)): Unable
  to be reassigned after creation. Every `let` variable in Rust is immutable by
  default unless marked `mut`.
- **Index** ([Lesson 8](chapters/08-tuples-and-arrays.md)): A zero-based
  `usize` position used to access one element of an array with `array[index]`.
- **Integer** ([Lesson 3](chapters/03-numbers-and-types.md)): A whole number
  with no decimal point (`i8`..`i128`, `isize` signed; `u8`..`u128`, `usize`
  unsigned).
- **Integration test** ([Lesson 39](chapters/39-testing.md)): A test file under
  a package's `tests/` directory compiled by Cargo as a separate external crate
  to exercise only the library's `pub` API.
- **Interior mutability** ([Lesson 36](chapters/36-smart-pointers.md)): A
  design pattern (such as `RefCell<T>`) that allows mutating inner data through
  a shared reference by enforcing borrowing rules at runtime instead of compile
  time.
- **Iterator** ([Lesson 33](chapters/33-iterators.md)): A type implementing
  `std::iter::Iterator` that yields elements one at a time via
  `next(&mut self) -> Option<Self::Item>`, powering `for` loops and adapter
  pipelines.
- **Iterator adapter** ([Lesson 34](chapters/34-iterator-adapters.md)): A lazy
  `Iterator` method (such as `map`, `filter`, `enumerate`, or `zip`) that wraps
  an iterator to produce a new iterator without doing work until consumed.

## J

- **Join handle** ([Lesson 47](chapters/47-threads.md)): The `JoinHandle<T>`
  returned by `std::thread::spawn` (or `Scope::spawn`); calling `.join()` waits
  for the thread to finish and returns `thread::Result<T>`.

## L

- **Lazy evaluation** ([Lesson 34](chapters/34-iterator-adapters.md)): Deferring
  computation until a value is actually requested; Rust iterator adapters do
  zero work until a consuming adapter or `for` loop calls `.next()`.
- **Let-else** ([Lesson 22](chapters/22-option.md)): A pattern binding
  (`let Pattern = value else { return ...; };`) that binds matched variables in
  the current scope or diverges early if the pattern does not match.
- **Lifetime** ([Lesson 16](chapters/16-lifetimes-first-look.md)): The stretch
  of code during which a reference is guaranteed by the borrow checker to point
  at valid, still-alive data.
- **Lifetime annotation** ([Lesson 16](chapters/16-lifetimes-first-look.md)): A
  label starting with an apostrophe (such as `'a`) that tells the borrow
  checker how the lifetimes of a function's input and output references relate
  (`E0106`).
- **Lifetime elision** ([Lesson 16](chapters/16-lifetimes-first-look.md)): The
  compiler's built-in rules for inferring obvious lifetime annotations
  automatically (such as a function with one input reference and one output
  reference).
- **Lifetime parameter** ([Lesson 35](chapters/35-lifetimes-in-depth.md)): A
  generic lifetime label declared in angle brackets on a struct, enum, `impl`,
  or function (such as `struct Excerpt<'a>`) tying borrowed fields or outputs
  to their source (`E0106`).
- **Lint** ([Lesson 59](chapters/59-clippy-and-rustfmt.md)): A static check
  run by `rustc` or Clippy that flags likely bugs, slow patterns, or
  non-idiomatic code at level `allow`, `warn`, `deny`, or `forbid`.
- **Lint group** ([Lesson 59](chapters/59-clippy-and-rustfmt.md)): A named
  collection of related Clippy lints (such as `clippy::correctness`,
  `clippy::style`, `clippy::perf`, or `clippy::pedantic`) that can be enabled
  or configured together.
- **Lockfile** ([Lesson 40](chapters/40-error-types.md)): The `Cargo.lock` file
  generated by Cargo to pin exact versions and checksums of all direct and
  transitive dependencies for reproducible builds (`--locked`).
- **Loop** ([Lesson 5](chapters/05-control-flow.md)): A control-flow construct
  (`loop`, `while`, or `for`) that repeats a block of code.
- **Loop label** ([Lesson 5](chapters/05-control-flow.md)): A name prefixed
  with a single quote (such as `'outer:`) attached to a loop so `break 'outer`
  or `continue 'outer` can target that loop from inside nested loops.

## M

- **Macro** ([Lesson 1](chapters/01-hello-world.md)): A code-generating
  construct in Rust, recognized by the `!` at the end of its name (such as
  `println!`). Macros expand into ordinary Rust code during compilation.
- **Macro hygiene** ([Lesson 57](chapters/57-declarative-macros.md)): Rust's
  guarantee that local variable bindings introduced inside a `macro_rules!`
  expansion do not collide with or shadow identically named variables in the
  caller's scope.
- **Marker trait** ([Lesson 50](chapters/50-send-and-sync.md)): A trait with no
  methods (such as `Send`, `Sync`, or `Copy`) that encodes a compile-time
  guarantee about a type.
- **Match guard** ([Lesson 26](chapters/26-patterns-in-depth.md)): An extra
  `if condition` attached to a `match` arm that must evaluate to `true` for
  that arm to be selected.
- **MaybeUninit** ([Lesson 62](chapters/62-miri-and-undefined-behavior.md)):
  The standard wrapper `std::mem::MaybeUninit<T>` for memory that may not be
  initialized yet, letting `unsafe` code write elements incrementally before
  calling `assume_init()`.
- **Method** ([Lesson 20](chapters/20-methods.md)): An associated function in
  an `impl` block whose first parameter is a `self` receiver (`&self`,
  `&mut self`, or `self`), called with dot syntax (`value.method()`).
- **Microbenchmark** ([Lesson 61](chapters/61-benchmarking-and-profiling.md)):
  A focused timing harness measuring one function in isolation (with warm-up,
  multiple samples, `--release`, and `black_box`).
- **Miri** ([Lesson 54](chapters/54-unsafe-rust.md)): An interpreter for Rust's
  mid-level intermediate representation (`cargo +nightly miri test`) that
  executes tests dynamically to detect undefined behavior such as dangling
  pointers, out-of-bounds reads, and aliasing violations.
- **Module** ([Lesson 27](chapters/27-modules-and-visibility.md)): A named
  namespace (`mod name`) that groups related code and controls what is private
  or `pub` across a crate.
- **Module path** ([Lesson 27](chapters/27-modules-and-visibility.md)): A
  `::`-separated route to an item inside the module tree, such as
  `crate::catalog::Item` or `super::helper`.
- **Monomorphization** ([Lesson 29](chapters/29-generics.md)): The compile-time
  process in which Rust generates specialized machine code for each concrete
  type passed to a generic function or type, giving generics zero runtime cost.
- **Move** ([Lesson 11](chapters/11-ownership-and-moves.md)): Transferring
  ownership of a value (such as a `String`) from one variable or function to
  another, invalidating the previous binding so it cannot be used again
  (`E0382`).
- **Move closure** ([Lesson 32](chapters/32-closures.md)): A closure written
  with the `move` keyword (`move |x| ...`) that takes ownership of all variables
  it captures from the enclosing scope.
- **MPSC** ([Lesson 48](chapters/48-channels.md)): "Multiple Producer, Single
  Consumer" (`std::sync::mpsc`), a channel design where `Sender` can be cloned
  for many sending threads while one `Receiver` consumes all messages.
- **Mutable** ([Lesson 2](chapters/02-variables-and-mutability.md)): Marked
  with `mut` so a variable's value may be changed in place.
- **Mutable reference** ([Lesson 13](chapters/13-mutable-references.md)): An
  exclusive read-write reference (`&mut T`) that lets code modify a borrowed
  value in place; at most one mutable reference to a value may be active at a
  time (`E0499`, `E0502`).
- **Mutex** ([Lesson 49](chapters/49-shared-state.md)): "Mutual Exclusion"
  lock (`std::sync::Mutex<T>`) that owns the inner data `T` and grants
  exclusive mutable access via a `MutexGuard` that unlocks automatically on
  `Drop`.

## N

- **Name mangling** ([Lesson 56](chapters/56-calling-rust-from-c.md)): Encoding
  module paths and crate hashes into compiled symbol names to prevent linker
  collisions; disabled for C FFI exports with `#[unsafe(no_mangle)]`.
- **Nested pattern** ([Lesson 26](chapters/26-patterns-in-depth.md)): A pattern
  that destructures compound values (structs, tuples, enums) multiple layers
  deep inside a single `match` arm or `let` binding.
- **Newline** ([Lesson 1](chapters/01-hello-world.md)): The line-break
  character, written as `\n` inside a string literal, that moves subsequent text
  onto the next line.
- **Niche optimization** ([Lesson 58](chapters/58-memory-layout-and-performance.md)):
  The compiler storing an enum discriminant (such as `Option::None`) inside an
  invalid bit pattern of its payload (such as null for `&T` or `0` for
  `NonZeroU32`) so `Option<T>` takes zero extra bytes.
- **NUL terminator** ([Lesson 55](chapters/55-calling-c-from-rust.md)): The
  zero byte (`\0`) that marks the end of a C string; `CString::new` appends one
  automatically and rejects Rust strings containing interior `\0` bytes.

## O

- **Operator overloading** ([Lesson 37](chapters/37-standard-traits.md)):
  Implementing traits from `std::ops` (such as `Add` for `+`) so standard
  operators work on custom types (`E0369` if missing).
- **Option** ([Lesson 22](chapters/22-option.md)): The standard library enum
  `Option<T>` (`Some(T)` or `None`) used instead of `null` to represent a value
  that may be absent.
- **Overflow** ([Lesson 3](chapters/03-numbers-and-types.md)): When an integer
  calculation produces a value outside its type's range (panics in debug builds
  and wraps in release builds unless you use `checked_`, `wrapping_`, or
  `saturating_` methods).
- **Owner** ([Lesson 11](chapters/11-ownership-and-moves.md)): The single
  variable currently responsible for a value and for freeing its resources when
  that variable leaves scope.
- **Ownership** ([Lesson 11](chapters/11-ownership-and-moves.md)): Rust's
  compile-time memory-management rules: every value has one owner at a time,
  and when that owner leaves scope, the value is freed automatically.

## P

- **Package** ([Lesson 1](chapters/01-hello-world.md)): A directory containing
  a `Cargo.toml` manifest and one or more crates that Cargo knows how to build
  and test.
- **Padding** ([Lesson 58](chapters/58-memory-layout-and-performance.md)):
  Unused bytes inserted by the compiler between fields or at the end of a
  struct to satisfy each field's alignment requirement.
- **Panic** ([Lesson 3](chapters/03-numbers-and-types.md)): An immediate,
  controlled program abort triggered when an unrecoverable runtime check fails
  (such as integer overflow in debug builds, out-of-bounds array indexing, or
  slicing inside a multi-byte UTF-8 character).
- **Panic boundary** ([Lesson 56](chapters/56-calling-rust-from-c.md)): A
  `std::panic::catch_unwind` wrapper at an `extern "C"` FFI entry point that
  converts unexpected panics into a C error code so unwinding never crosses
  into foreign code.
- **Parameter** ([Lesson 4](chapters/04-functions-and-expressions.md)): A named
  input variable declared with an explicit type in a function's signature.
- **Parsing** ([Lesson 6](chapters/06-reading-input.md)): Converting text (such
  as `"42"`) into a typed value (such as the `i32` integer `42`) using
  `.parse::<T>()`.
- **Path** ([Lesson 42](chapters/42-files-and-io.md)): A filesystem location
  represented portably by `&Path` (borrowed) or `PathBuf` (owned), joined with
  `.join(...)` instead of hard-coded slashes.
- **Pattern matching** ([Lesson 6](chapters/06-reading-input.md)): Inspecting a
  value with `match` and running the arm whose pattern matches its shape (such
  as `Ok(value)` or `Err(_)`).
- **Pointer** ([Lesson 10](chapters/10-stack-and-heap.md)): A memory address
  stored in a variable or header (such as a `String`'s `ptr` field on the
  stack) that points to where data lives in memory.
- **Positional argument** ([Lesson 41](chapters/41-command-line-arguments.md)):
  A command-line argument identified by its position rather than a `--flag`
  name (such as the message in `echo-banner "hello"`).
- **Profiler** ([Lesson 61](chapters/61-benchmarking-and-profiling.md)): A
  measurement tool (such as Linux `perf`, macOS Instruments, or
  `cargo flamegraph`) that samples call stacks while a program runs to pinpoint
  CPU or allocation hot spots.
- **Property-based testing** ([Lesson 63](chapters/63-fuzzing-and-property-tests.md)):
  Testing invariants (using `proptest`) across hundreds of randomly generated
  inputs rather than only a few hand-picked examples.
- **Pseudorandom number generator** ([Lesson 9](chapters/09-times-table-quiz.md)):
  An algorithm (such as a Linear Congruential Generator) that computes a
  repeatable sequence of seemingly random numbers from a starting seed.

## Q

- **Question mark operator** ([Lesson 23](chapters/23-result-and-errors.md)):
  The `?` postfix operator that unwraps an `Ok` (or `Some`) value or returns
  the `Err` (or `None`) early from the enclosing function.

## R

- **RAII** ([Lesson 17](chapters/17-drop-and-cleanup.md)): "Resource
  Acquisition Is Initialization" -- tying a resource's lifetime and cleanup to
  the owning variable's scope so `Drop` releases it automatically at `}`.
- **Range** ([Lesson 5](chapters/05-control-flow.md)): A sequence of
  consecutive numbers written `start..end` (excluding `end`) or `start..=end`
  (including `end`).
- **Raw pointer** ([Lesson 54](chapters/54-unsafe-rust.md)): An unchecked
  memory address (`*const T` or `*mut T`) that may be null, dangling, or
  aliased; creating one with `&raw const` or `&raw mut` is safe, while
  dereferencing it requires `unsafe` (`E0133`).
- **Re-export** ([Lesson 27](chapters/27-modules-and-visibility.md)): Using
  `pub use` to expose an item from a deeper submodule at a shorter public path
  (such as the crate root).
- **Receiver** ([Lesson 20](chapters/20-methods.md)): A method's first
  parameter (`&self`, `&mut self`, or `self`), specifying whether the method
  borrows, mutably borrows, or consumes the instance it is called on.
- **Recursive descent** ([Lesson 38](chapters/38-expression-calculator.md)): A
  top-down parsing technique where each grammar rule is written as a function,
  encoding operator precedence directly in the order those functions call one
  another.
- **Reference** ([Lesson 12](chapters/12-borrowing.md)): A non-owning pointer
  (`&T`) that lets you access a value owned by another variable without taking
  ownership of it.
- **Reference counting** ([Lesson 36](chapters/36-smart-pointers.md)): Sharing
  ownership of a heap value (`Rc<T>`) by tracking how many handles point to it
  and freeing the value when the strong count reaches zero.
- **Regression test** ([Lesson 60](chapters/60-debugging.md)): A permanent
  automated test added after fixing a bug that reproduces the exact failing
  input so the same bug cannot silently reappear later.
- **Result** ([Lesson 23](chapters/23-result-and-errors.md)): The standard
  library enum `Result<T, E>` (`Ok(T)` or `Err(E)`) representing an operation
  that can either succeed with a value or fail with an error.
- **Return type** ([Lesson 4](chapters/04-functions-and-expressions.md)): The
  type written after `->` in a function signature declaring what kind of value
  the function hands back.
- **Round-trip property** ([Lesson 63](chapters/63-fuzzing-and-property-tests.md)):
  A property-test invariant stating that encoding a value and immediately
  decoding it (`parse(&format(&x)) == Ok(x)`) recovers the exact original value.
- **rustup** ([Lesson 1](chapters/01-hello-world.md)): The official Rust
  toolchain installer and version manager. It installs `rustc`, `cargo`,
  `rustfmt`, and `clippy`, and switches versions automatically when a project
  has a `rust-toolchain.toml`.
- **RwLock** ([Lesson 49](chapters/49-shared-state.md)): "Reader-Writer Lock"
  (`std::sync::RwLock<T>`) that allows any number of concurrent `.read()`
  guards or one exclusive `.write()` guard at runtime.

## S

- **Safety invariant** ([Lesson 54](chapters/54-unsafe-rust.md)): A condition
  that the compiler cannot check automatically and that the programmer must
  uphold (and document in a `// SAFETY:` comment) for an `unsafe` block to
  avoid undefined behavior.
- **Scope** ([Lesson 2](chapters/02-variables-and-mutability.md)): The region
  inside curly braces (`{ ... }`) where a variable binding is alive and usable.
- **Scoped thread** ([Lesson 47](chapters/47-threads.md)): A thread launched
  inside `std::thread::scope` that is guaranteed to finish before the scope
  returns, allowing it to borrow non-`'static` stack data safely.
- **Seed** ([Lesson 9](chapters/09-times-table-quiz.md)): The starting integer
  passed into a pseudorandom number generator; using the same seed always
  reproduces the exact same sequence of numbers.
- **Seed corpus** ([Lesson 63](chapters/63-fuzzing-and-property-tests.md)): A
  small directory of initial sample inputs given to a fuzzer so it starts from
  valid structure and mutates deeper into a parser quickly.
- **Send** ([Lesson 50](chapters/50-send-and-sync.md)): Marker auto trait
  indicating that ownership of a value can be safely transferred to another
  thread (`Rc<T>` is not `Send`).
- **Serialization** ([Lesson 43](chapters/43-serialization.md)): Converting
  in-memory Rust structs and enums into a structured text or binary format
  (such as JSON with `serde` and `serde_json`) for storage or transmission.
- **Shadowing** ([Lesson 2](chapters/02-variables-and-mutability.md)):
  Declaring a new variable with `let` using the same name as an earlier one,
  hiding the previous binding inside the current scope (even with a new type).
- **Shared reference** ([Lesson 12](chapters/12-borrowing.md)): An immutable
  reference (`&T`); any number of shared references to the same value may
  coexist because none of them can mutate the data (`E0596`).
- **Shrinking** ([Lesson 63](chapters/63-fuzzing-and-property-tests.md)): The
  automatic process in `proptest` that simplifies a randomly generated failing
  input step by step until it finds the minimal counterexample.
- **Slice** ([Lesson 14](chapters/14-slices.md)): A borrowed, non-owning view
  (`&str`, `&[T]`, or `&mut [T]`) into a contiguous range of elements inside a
  `String` or array, stored as a pointer and a length with zero copying.
- **Smart pointer** ([Lesson 36](chapters/36-smart-pointers.md)): A data
  structure that owns or manages a pointer to heap data along with extra
  metadata or ownership rules (such as `Box<T>`, `Rc<T>`, `RefCell<T>`,
  `String`, and `Vec<T>`).
- **Soundness** ([Lesson 54](chapters/54-unsafe-rust.md)): The property that a
  safe API encapsulating `unsafe` code can never be made to trigger undefined
  behavior by any safe caller, regardless of inputs or call order.
- **Source error** ([Lesson 40](chapters/40-error-types.md)): The lower-level
  underlying error returned by `std::error::Error::source()` (or wired via
  `#[source]` / `#[from]` in `thiserror`) that caused a higher-level error.
- **Source span** ([Lesson 45](chapters/45-parsing-text-formats.md)): A
  1-based `(line, col)` source position attached to a parser error so users can
  locate the exact character that caused a failure.
- **Stack** ([Lesson 10](chapters/10-stack-and-heap.md)): A fast, last-in,
  first-out region of memory where fixed-size local variables and function
  call frames live and are automatically popped when a function returns.
- **Stack frame** ([Lesson 10](chapters/10-stack-and-heap.md)): The region on
  the stack reserved for one active function call's parameters and local
  variables.
- **Stacked Borrows** ([Lesson 62](chapters/62-miri-and-undefined-behavior.md)):
  The dynamic aliasing model used by Miri that tracks a stack of active borrow
  tags per memory location to catch invalidated raw pointers and overlapping
  mutable references.
- **Standard error** ([Lesson 60](chapters/60-debugging.md)): The diagnostic
  output stream (`std::io::stderr()`, written to by `eprintln!` and `dbg!`)
  kept separate from `stdout` so logs and errors do not pollute piped data.
- **Standard input** ([Lesson 6](chapters/06-reading-input.md)): The default
  input stream (`std::io::stdin()`) where a program reads lines typed at the
  terminal or piped from another command.
- **Statement** ([Lesson 1](chapters/01-hello-world.md)): An instruction that
  performs an action and usually ends with a semicolon (`;`).
- **Static dispatch** ([Lesson 31](chapters/31-trait-objects.md)): Resolving
  trait method calls at compile time through monomorphization (`<T: Trait>` or
  `impl Trait`), with zero runtime indirection.
- **Static library** ([Lesson 56](chapters/56-calling-rust-from-c.md)): A
  C-linkable archive (`crate-type = ["staticlib"]`, producing `.a` on
  Linux/macOS or `.lib` on Windows MSVC) containing compiled Rust code and its
  dependencies for a foreign linker.
- **Static lifetime** ([Lesson 35](chapters/35-lifetimes-in-depth.md)): The
  special lifetime `'static`, meaning a reference remains valid for the entire
  duration of the running program (such as string literals `&'static str`).
- **String literal** ([Lesson 1](chapters/01-hello-world.md)): Fixed text
  written directly in source code inside double quotes, such as
  `"Hello, World!"`.
- **String slice** ([Lesson 7](chapters/07-strings.md)): A borrowed, read-only
  view into UTF-8 text, written `&str`. String literals have type `&str`.
- **Struct** ([Lesson 19](chapters/19-structs.md)): A custom compound type that
  bundles related named fields under one type name.
- **Struct update syntax** ([Lesson 19](chapters/19-structs.md)): Writing
  `..other` inside a struct literal to fill in every remaining field by copying
  or moving it from `other`.
- **Subcommand** ([Lesson 46](chapters/46-todo-app.md)): A named action inside
  a multi-command CLI (such as `todo add`, `todo list`, or `cargo test`)
  modeled with `#[derive(Subcommand)]` in `clap`.
- **Sync** ([Lesson 50](chapters/50-send-and-sync.md)): Marker auto trait
  indicating that `&T` can be safely shared across threads (`T: Sync` iff
  `&T: Send`; `RefCell<T>` is not `Sync`, while `Mutex<T>` is).

## T

- **Task** ([Lesson 51](chapters/51-async-basics.md)): A lightweight
  asynchronous unit of execution spawned onto an async runtime with
  `tokio::spawn`, requiring `Send + 'static` on a multi-threaded executor.
- **TCP** ([Lesson 52](chapters/52-async-networking.md)): "Transmission Control
  Protocol", a reliable, ordered, connection-oriented byte stream accessed in
  Tokio via `TcpListener` and `TcpStream`.

- **Test** ([Lesson 1](chapters/01-hello-world.md)): A function marked with
  `#[test]` that `cargo test` runs automatically to verify that your program
  behaves as expected.
- **Test harness** ([Lesson 39](chapters/39-testing.md)): The test runner
  compiled automatically by `cargo test` to discover, execute, filter, and
  report unit, integration, and doc tests.
- **Thread** ([Lesson 47](chapters/47-threads.md)): An independent path of
  execution scheduled by the operating system; spawned in Rust via
  `std::thread::spawn` or `std::thread::scope`.
- **Token** ([Lesson 38](chapters/38-expression-calculator.md)): One atomic
  unit produced by a lexer from raw text (such as a number, operator, or
  parenthesis) before parsing.
- **Token tree** ([Lesson 57](chapters/57-declarative-macros.md)): Either a
  single Rust syntax token or a balanced delimited group (`(...)`, `[...]`, or
  `{...}`) matched by `$x:tt` in `macro_rules!`.
- **Tombstone** ([Lesson 64](chapters/64-capstone-key-value-store.md)): A
  special deletion record (`OP_DEL`) appended to an append-only log so replay
  knows a key was deleted without rewriting earlier bytes of the file.
- **Torn write** ([Lesson 64](chapters/64-capstone-key-value-store.md)): A
  partially written record at the end of a log file left behind when a process
  or machine crashes before all bytes of the frame reach disk.
- **Trait** ([Lesson 30](chapters/30-traits.md)): A named contract of methods
  (required or default) that different types can implement with
  `impl Trait for Type` to share behavior.
- **Trait bound** ([Lesson 30](chapters/30-traits.md)): A constraint on a
  generic type parameter (such as `<T: Summary>` or `&impl Summary`) requiring
  that concrete types implement specific traits (`E0277`).
- **Trait object** ([Lesson 31](chapters/31-trait-objects.md)): A dynamically
  sized value behind a pointer (`&dyn Trait` or `Box<dyn Trait>`) that pairs a
  data pointer with a vtable pointer so different concrete types can be mixed
  at runtime.
- **Tuple** ([Lesson 8](chapters/08-tuples-and-arrays.md)): A fixed-size group
  of values that may have different types, written in parentheses such as
  `("Ada", 95_u32, true)`.
- **Tuple struct** ([Lesson 19](chapters/19-structs.md)): A named `struct`
  whose fields have types but no names (such as `struct Kilometers(f64)`),
  creating a distinct type accessed with `.0`, `.1`, and so on.
- **Turbofish** ([Lesson 6](chapters/06-reading-input.md)): The `::<Type>`
  syntax (such as `.parse::<i32>()`) used to tell the compiler which concrete
  type a generic function should produce.
- **Type** ([Lesson 3](chapters/03-numbers-and-types.md)): The kind of data a
  value represents (such as `i32`, `f64`, `bool`, or `char`), determining what
  operations are valid on it.
- **Type annotation** ([Lesson 3](chapters/03-numbers-and-types.md)): Writing
  `: Type` explicitly on a variable or constant, such as `let count: u8 = 200;`.
- **Type inference** ([Lesson 3](chapters/03-numbers-and-types.md)): The
  compiler's ability to deduce a value's type automatically from context.
- **Type parameter** ([Lesson 29](chapters/29-generics.md)): A placeholder type
  name declared in angle brackets (such as `<T>` or `<A, B>`) on a generic
  function, struct, enum, or `impl` block.

## U

- **Undefined behavior** ([Lesson 54](chapters/54-unsafe-rust.md)): A violation
  of Rust's memory or aliasing rules inside `unsafe` code (such as
  dereferencing a null or dangling pointer) that invalidates compiler
  assumptions and makes program behavior unpredictable.
- **Unicode scalar value** ([Lesson 7](chapters/07-strings.md)): A single
  Unicode character represented by Rust's `char` type, encoded as 1 to 4 bytes
  in UTF-8.
- **Unit test** ([Lesson 39](chapters/39-testing.md)): A test function inside a
  `#[cfg(test)] mod tests` module beside the code it tests, able to check both
  private helpers and `pub` items while excluded from normal builds.
- **Unit type** ([Lesson 4](chapters/04-functions-and-expressions.md)): The
  type `()`, representing no meaningful value; returned by statements and
  functions that omit `->`.
- **Unsafe Rust** ([Lesson 54](chapters/54-unsafe-rust.md)): The small opt-in
  subset of Rust unlocked by `unsafe` that permits five unchecked operations
  (raw pointer dereference, calling `unsafe fn`, `static mut`, implementing
  `unsafe trait`, and `union` field reads) without disabling the borrow checker
  on safe references.
- **UTF-8** ([Lesson 7](chapters/07-strings.md)): The variable-width text
  encoding used by all Rust strings (`&str` and `String`), storing each
  character in 1 to 4 bytes while keeping plain ASCII at 1 byte per character.

## V

- **Variable** ([Lesson 2](chapters/02-variables-and-mutability.md)): A name
  bound to a value with `let`.
- **Variant** ([Lesson 21](chapters/21-enums-and-match.md)): One of the named
  possibilities inside an `enum` (unit-like, tuple-like, or struct-like).
- **Vector** ([Lesson 24](chapters/24-vectors.md)): A growable, heap-allocated
  list of same-type elements (`Vec<T>`) backed by a contiguous buffer.
- **Visibility** ([Lesson 27](chapters/27-modules-and-visibility.md)): Whether
  an item or struct field is private (the default) or `pub` and accessible from
  outside its defining module (`E0603`, `E0616`).
- **Vtable** ([Lesson 31](chapters/31-trait-objects.md)): A compiler-generated
  table of function pointers ("virtual method table") referenced by a trait
  object so Rust can invoke the right concrete method at runtime.

## W

- **Warm-up** ([Lesson 61](chapters/61-benchmarking-and-profiling.md)): Untimed
  iterations executed before benchmark recording begins so CPU caches,
  frequency scaling, and branch predictors settle into steady state.
- **Weak reference** ([Lesson 36](chapters/36-smart-pointers.md)): A non-owning
  handle (`Weak<T>` created by `Rc::downgrade`) that does not keep a value
  alive and must be upgraded via `.upgrade() -> Option<Rc<T>>`, breaking
  reference cycles.
- **Where clause** ([Lesson 30](chapters/30-traits.md)): A `where T: TraitA +
  TraitB` section placed after a function's return type to keep complex or
  multi-parameter trait bounds readable.
- **Wildcard pattern** ([Lesson 21](chapters/21-enums-and-match.md)): The `_`
  pattern in a `match` arm (or binding) that matches any remaining value
  without binding it to a name.
- **Worker pool** ([Lesson 48](chapters/48-channels.md)): A fixed set of
  long-lived worker threads that receive jobs from channels and return results,
  avoiding the overhead of spawning a new OS thread for every small task.
