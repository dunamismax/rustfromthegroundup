<div align="center">

# Rust From The Ground Up

**A free, progressive course in Rust: small, runnable programs that take you
from your first `println!` to ownership, traits, iterators, threads, async
networking and a capstone you build yourself, and every program checked by the
compiler, its own tests and CI.**

## rustfromthegroundup.com *(coming soon)*

Free &middot; Open source &middot; No sign-up &middot; No ads or third-party trackers

The sister course to [C From The Ground Up](https://cfromthegroundup.com).

</div>

> **Status: in active development (all 64 lessons complete; website next).**
> The foundation, verification tooling (`cargo xtask verify`), mdBook skeleton,
> and all eight parts of the curriculum -- Part 1 (First Steps, Lessons 1-9),
> Part 2 (Ownership, Lessons 10-18), Part 3 (Modeling Data, Lessons 19-28),
> Part 4 (Abstraction, Lessons 29-38), Part 5 (Building Programs, Lessons
> 39-46), Part 6 (Fearless Concurrency, Lessons 47-53), Part 7 (Under the Hood,
> Lessons 54-58), and Part 8 (The Toolsmith Path, Lessons 59-64 including the
> capstone key-value store) -- are built, reviewed, and verified (192
> self-checking exercises, 256 quiz questions, 30 compiler-error examples).
> The website (`Phase W`) is next in the order [BUILD.md](BUILD.md) sets out.

## Why another Rust course

There are good Rust books. This course is built differently:

- **Every lesson is a small program you can run, and its comments are the
  lesson.** You read the code top to bottom and it explains itself as it goes.
  No lesson asks you to type in a fragment that only works in someone else's
  project.
- **The compiler is your teacher, and the course shows it at work.** Rust's
  error messages are part of the lesson. Every compiler error the course shows
  you, such as "borrow of moved value" (`E0382`), is a real file that CI
  compiles to check it still fails with that exact error code.
- **Nothing is claimed that is not checked.** Each lesson has tests for what
  its comments say the program does, and CI runs them on Linux, macOS and
  Windows with warnings and Clippy lints as errors.
- **Exercises that check themselves.** Every lesson ends with exercises. Each
  one is a small Cargo package with a starter file and tests: run
  `cargo test` and you know whether you got it. Worked solutions, with
  comments that explain why, are there when you want them.
- **"Will it compile?" and "What does it print?" questions** after each lesson.
  The answers come from the compiler itself, so they are never wrong.
- **One idea at a time.** A lesson only uses what earlier lessons taught, or
  explains a new idea where it first appears. Ownership gets a whole part, not
  a chapter.
- **Real programs at the end.** The course closes with a command-line tool,
  a multithreaded program, an async chat server, unsafe code and C interop
  (calling the code you wrote in the C course), and a capstone.

## What you will learn

Eight parts, taken in order. The full lesson list, with what each lesson
teaches and how it is checked, is in [BUILD.md](BUILD.md#the-curriculum).

| Part | What it covers |
| --- | --- |
| **1. First Steps** | Hello, Cargo; variables and mutability; numbers and overflow; functions and expressions; control flow; reading input; strings; tuples and arrays |
| **2. Ownership** | Moves, borrowing, the borrow rules, slices, `Copy` and `Clone`, `Drop`, and the stack and the heap |
| **3. Modeling Data** | Structs and methods, enums and `match`, `Option`, `Result` and `?`, `Vec`, `HashMap`, pattern matching, and modules |
| **4. Abstraction** | Generics, traits, trait objects, closures, iterators, lifetimes in depth, smart pointers and the standard traits |
| **5. Building Programs** | Testing, error types, command-line arguments, files, serialization, your own `grep` and a project you plan and finish |
| **6. Fearless Concurrency** | Threads, channels, shared state, `Send` and `Sync`, async and await, and an async chat server |
| **7. Under the Hood** | `unsafe`, raw pointers, calling C from Rust (and Rust from C), and declarative macros |
| **8. The Toolsmith Path** | Clippy and rustfmt, debugging, benchmarking and profiling, Miri, fuzzing, and the capstone |

## How you will take it

- **On the website** (the main way): each lesson as a page, the explanation
  first and then the full program with line numbers, a "Run in the Playground"
  button for lessons that need only the standard library, copy-ready
  `cargo` commands, progress tracking in your browser, search, light and dark
  themes, and downloads of any lesson or the whole course.
- **As a book:** the same lessons as an mdBook on GitHub Pages, kept as a
  mirror that links every page to the site.
- **From this repository:** every lesson is a Cargo package. Clone it and run
  any lesson with one command:

  ```sh
  git clone https://github.com/dunamismax/rustfromthegroundup.git
  cd rustfromthegroundup
  cargo run -p l01-hello-world
  ```

You need Rust, installed with [rustup](https://rustup.rs). The repository pins
the toolchain in `rust-toolchain.toml`, so the right version installs itself
the first time you run `cargo`. Windows works natively: no WSL needed.

## Working on the project

Start with [AGENTS.md](AGENTS.md): the layout, the conventions every lesson
follows, and the checks. [BUILD.md](BUILD.md) is the plan, the curriculum and
the record of decisions. One command will run the full local gate, the same
checks CI runs:

```sh
cargo xtask verify
```

Found a mistake, or a comment that confused you? A wrong comment is a bug.
Please [open an issue](https://github.com/dunamismax/rustfromthegroundup/issues/new).

## License

[MIT](LICENSE).

Rust and the Rust logo are trademarks of the Rust Foundation. This course is
an independent project and is not affiliated with or endorsed by the Rust
Foundation or the Rust Project.
