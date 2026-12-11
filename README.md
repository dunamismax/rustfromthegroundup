<div align="center">

<a href="https://rustfromthegroundup.com"><img src="site/src/lib/assets/favicon.svg" alt="" width="88" height="88"></a>

# Rust From The Ground Up

**A free, progressive course in Rust: 64 small, runnable programs that take you
from your first `println!` to ownership, traits, iterators, threads, async
networking, `unsafe` Rust and a persistent key-value store capstone you build
yourself.**

## [Start learning at rustfromthegroundup.com &rarr;](https://rustfromthegroundup.com)

[Start lesson 1](https://rustfromthegroundup.com/lessons/01-hello-world) &middot;
[Browse all 64 lessons](https://rustfromthegroundup.com/lessons) &middot;
[Set up Rust](https://rustfromthegroundup.com/setup)

Free &middot; Open source &middot; No sign-up &middot; No ads, no analytics, no trackers

The [privacy policy](https://rustfromthegroundup.com/privacy) lists exactly what the site records.

The sister course to [C From The Ground Up](https://cfromthegroundup.com).

<br>

<a href="https://rustfromthegroundup.com">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/images/site/home-dark.png">
    <img src="assets/images/site/home-light.png" alt="The rustfromthegroundup.com home page: Learn Rust from the ground up, with Start lesson 1 and Browse the course buttons next to a terminal running cargo run -p l01-hello-world." width="900">
  </picture>
</a>

</div>

## The course website

**[rustfromthegroundup.com](https://rustfromthegroundup.com) is the best way to
take this course.** It is built directly from the files in this repository, so
it always shows the exact code that compiles and passes CI here, and it adds
everything you want while learning:

- **Lessons made for reading.** Each lesson is a page: the explanation first,
  then the full program with line numbers and syntax highlighting, where the
  comments are the lesson.
- **Compiler errors as lessons.** 30 deliberate compiler-error cards with the
  exact `rustc` diagnostic, a link to the official error index, and the fix —
  all verified in CI to fail with their stated error codes.
- **Interactive quizzes and self-checking exercises.** 256 compiler-verified
  quiz questions with instant feedback and explanations, plus 192 Cargo
  exercises with `cargo test` commands and worked solutions behind a disclosure.
- **Run code without installing anything.** "Run in the Playground" opens
  standard-library lessons in the official Rust Playground (edition 2024),
  ready to run.
- **Track your progress.** Mark lessons complete, see how far you are through
  each part, pick up where you left off, and export or import your progress
  between devices with a browser-only transfer code.
- **Find anything.** Search every lesson, heading, glossary term and code
  comment. Press `/` or `Ctrl/Cmd+K` anywhere on the site.
- **Take it with you.** Download any source file, any lesson (with its
  exercises and solutions) as a zip, or the
  [whole course](https://rustfromthegroundup.com/downloads/rust-from-the-ground-up.zip).
- **Built for everyone.** Light and dark themes, full keyboard navigation (`j`
  and `k` move between lessons), automated WCAG 2.2 AA accessibility checks in
  both themes, and native setup instructions for Linux, macOS and Windows.

<table>
  <tr>
    <td width="50%">
      <a href="https://rustfromthegroundup.com/lessons/11-ownership-and-moves">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="assets/images/site/lesson-dark.png">
          <img src="assets/images/site/lesson-light.png" alt="Lesson 11, Ownership and Moves, on the site: the course sidebar, the lesson text, compiler-error card, and an on-this-page outline.">
        </picture>
      </a>
      <p align="center"><sub>Every lesson explained in plain language</sub></p>
    </td>
    <td width="50%">
      <a href="https://rustfromthegroundup.com/lessons/11-ownership-and-moves#full-source">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="assets/images/site/code-dark.png">
          <img src="assets/images/site/code-light.png" alt="The full source of lesson 11 on the site, with line numbers and Copy, Download and View on GitHub buttons.">
        </picture>
      </a>
      <p align="center"><sub>The full program, with the comments as the lesson</sub></p>
    </td>
  </tr>
</table>

## What you will learn

Eight parts, 64 lessons, taken in order. Each lesson only uses ideas that
earlier lessons taught, or explains a new idea where it first appears.

| Part | Lessons | What it covers |
| --- | --- | --- |
| [**1. First Steps**](https://rustfromthegroundup.com/parts/1) | 1-9 | Hello, Cargo; variables and mutability; numbers and overflow; functions and expressions; control flow; reading input; strings; tuples and arrays; times-table quiz |
| [**2. Ownership**](https://rustfromthegroundup.com/parts/2) | 10-18 | Stack and heap diagrams, moves, borrowing, mutable references, slices, `Copy` and `Clone`, lifetimes, `Drop`, and a zero-clone text statistics tool |
| [**3. Modeling Data**](https://rustfromthegroundup.com/parts/3) | 19-28 | Structs and methods, enums and `match`, `Option`, `Result` and `?`, `Vec`, `HashMap`, pattern matching, modules, and a contact book |
| [**4. Abstraction**](https://rustfromthegroundup.com/parts/4) | 29-38 | Generics, traits, trait objects, closures, iterators, lifetimes in depth, smart pointers, standard traits, and an expression calculator |
| [**5. Building Programs**](https://rustfromthegroundup.com/parts/5) | 39-46 | Testing, error types (`thiserror`, `anyhow`), CLI arguments (`clap`), files and I/O, serialization (`serde`), your own `grep`, text parsing, and a to-do app |
| [**6. Fearless Concurrency**](https://rustfromthegroundup.com/parts/6) | 47-53 | Threads, channels, shared state, `Send` and `Sync`, async and await (`tokio`), async TCP networking, and a multi-client chat server |
| [**7. Under the Hood**](https://rustfromthegroundup.com/parts/7) | 54-58 | `unsafe` Rust, calling C from Rust, calling Rust from C, declarative macros, and memory layout and performance |
| [**8. The Toolsmith Path**](https://rustfromthegroundup.com/parts/8) | 59-64 | Clippy and rustfmt, debugging, benchmarking and profiling, Miri, fuzzing and property tests, and a persistent key-value store capstone |

**[Start with lesson 1: Hello, World! &rarr;](https://rustfromthegroundup.com/lessons/01-hello-world)**

## Other ways to read it

- **The book edition:** the same lessons as an
  [mdBook on GitHub Pages](https://dunamismax.github.io/rustfromthegroundup/).
  It is kept as a mirror, and every page links to its lesson on the site.
- **From this repository:** every lesson is a Cargo package. Clone it and run
  any lesson natively on Linux, macOS or Windows with one command:

  ```sh
  git clone https://github.com/dunamismax/rustfromthegroundup.git
  cd rustfromthegroundup
  cargo run -p l01-hello-world
  ```

  Run self-checking exercises inside `exercises/`:

  ```sh
  cd exercises
  cargo test -p x01-1-greeting
  ```

You need Rust, installed with [rustup](https://rustup.rs) (see the
[setup guide](https://rustfromthegroundup.com/setup)). The repository pins the
toolchain in `rust-toolchain.toml`, so the right version installs itself the
first time you run `cargo`. Windows works natively: no WSL needed.

## Working on the project

The website lives in [`site/`](site/) (SvelteKit 3, Svelte 5, TypeScript,
Tailwind CSS 4) and reads the lessons, exercises, solutions, quizzes and
chapters directly at build time; [`site/README.md`](site/README.md) has the
developer quick start and [`site/deploy/README.md`](site/deploy/README.md) has
the production deploy runbook.

One command runs the full local gate, the same checks CI runs:

```sh
cargo xtask verify
```

It checks formatting, Clippy with warnings denied, all lesson unit/integration/doc
tests, all 30 deliberate compiler-error examples, all 192 exercises (both
failing starters and passing solutions), all 256 compiler-verified quiz
questions, all 112 binary run cases (normal input, garbage and EOF), the mdBook
build and internal links, `cargo deny`, and the website check, lint, tests and
production build.

- [CONTRIBUTING.md](CONTRIBUTING.md) -- how to report a mistake, send a
  correction and run the checks
- [SECURITY.md](SECURITY.md) -- how to report a security problem privately
- [AGENTS.md](AGENTS.md) -- repository layout, conventions and verification
- [BUILD.md](BUILD.md) -- the curriculum, decisions and build tracker
- [CHANGELOG.md](CHANGELOG.md) -- releases

Found a mistake, or a comment that confused you? A wrong comment is a bug.
Please [open an issue](https://github.com/dunamismax/rustfromthegroundup/issues/new).

## License

[MIT](LICENSE).

Rust and the Rust logo are trademarks of the Rust Foundation. Rust From The
Ground Up is an independent project and is not affiliated with or endorsed by
the Rust Foundation or the Rust Project.
