# Contributing

Thank you for helping make Rust From The Ground Up clearer and more accurate.
A wrong or confusing comment is a bug, and small reports are always welcome.

## Report a problem

[Open an issue](https://github.com/dunamismax/rustfromthegroundup/issues/new/choose).
There are two forms:

- **Lesson correction**: a comment or chapter explanation that is wrong or
  confusing, code that does not do what its comments say, a compiler error or
  warning, a quiz with a confusing option, or an exercise that uses something
  the course has not taught yet.
- **Site problem**: something broken, slow or hard to use on
  `rustfromthegroundup.com` or the mdBook mirror.

Say which lesson or page, what you expected, and what happened. For a compile
or run problem, include your operating system, the output of `rustc --version`
and `cargo --version`, and the exact command and output.

For a security problem with the website or build/deploy scripts, please do not
open a public issue. See [SECURITY.md](SECURITY.md).

## Pull requests

Issues are welcome for anything. Small pull requests are welcome for
corrections: one fix per pull request, with the checks below passing. For a
larger change or a new feature, open an issue first so we can agree on it
before you spend time on it.

### What a pull request should follow

- **Lesson files under `lessons/` are the single source of truth.** Chapters in
  `src/chapters/` embed them with mdBook `{{#include}}`. Never copy lesson
  source directly into a chapter. If you change what a lesson teaches, update
  its prose, compiler-error examples, quiz and exercises together.
- **Keep lessons beginner-friendly.** Never use a language feature before the
  lesson that introduces it, explain every new concept where it first appears,
  and add new UPPERCASE terms to `src/glossary.md`.
- **No warnings or Clippy lints.** All lessons compile cleanly under the
  pinned toolchain in `rust-toolchain.toml`, using Rust 2024 edition.
- **Preserve published slugs and package names.** People link to lessons and
  chapters, so published lesson folders, package names and URLs are never
  renamed or moved.
- **Include a check with every fix.** When fixing a bug in a lesson or check,
  add a test, run case or checker self-test that fails without your fix.

[AGENTS.md](AGENTS.md) documents the full layout and conventions. Its rules
about committing straight to `main` and skipping pull requests apply only to
the maintainer's own checkout: contributors should work on a branch in a fork
as usual.

## Run the checks

One command runs the full local gate (the same checks CI runs on Linux, macOS
and Windows):

```sh
cargo xtask verify
```

You need:

- [rustup](https://rustup.rs) (automatically installs the pinned Rust
  toolchain, `rustfmt` and `clippy` from `rust-toolchain.toml`)
- `mdbook` (pinned version in [AGENTS.md](AGENTS.md#18-toolchain))
- `cargo-deny` (pinned version in [AGENTS.md](AGENTS.md#18-toolchain))

You can also run individual checks while iterating:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo xtask check-compile-fail
cargo xtask check-exercises
cargo xtask check-quizzes
cargo xtask check-run
cargo xtask check-book
cargo deny check
```

## License

By contributing you agree that your contribution is released under the
project's [MIT License](LICENSE).
