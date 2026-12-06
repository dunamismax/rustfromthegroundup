# Rust From The Ground Up build history

Completed steps, closed phases, and older handoff entries moved word for word
out of `BUILD.md` once their `Evidence:`, `CI:`, and (where applicable)
`Deployed:` lines are complete.

Agents do not read this file during normal work; durable conventions belong in
`AGENTS.md`.

<!-- NEWEST ENTRIES BELOW THIS LINE -->

## 2026-12-06

### Phase 0 steps completed (`P0.1`-`P0.4`, `P0.6`)

- [x] **P0.1 · Repository bootstrap** · Depends on: none
  - [x] `LICENSE` (`Q-1`), `.gitignore` (`target/`, `book/`, site outputs,
        `.env`), `.gitattributes` (LF everywhere), `.editorconfig`,
        `CHANGELOG.md`, `CONTRIBUTING.md` (how to report a mistake, run the
        checks, what a pull request should contain), `SECURITY.md`, issue
        forms (lesson correction, site problem), `docs/build-history.md` with
        its marker line.
  - [x] Root `Cargo.toml` workspace (`members = ["lessons/*", "xtask"]`,
        `resolver = "3"`, `[workspace.package]` with edition 2024 and
        `rust-version` per `Q-4`, `[workspace.lints]` per AGENTS.md section 8,
        empty `[workspace.dependencies]`), `rust-toolchain.toml` pinning
        `1.99.1` with rustfmt and clippy, `rustfmt.toml` and `clippy.toml`
        with a comment on every setting.
  - [x] When the Codeberg repository exists (`Q-7`), add its push URL so one
        `git push origin main` updates both; until then record it under
        **Waiting on the maintainer**.
  - Evidence: `84c3229` — built with `Q-1` (MIT) and `Q-4` (`rust-version = "1.99"`) defaults; verified by `cargo xtask verify` (all 9 gates passing locally and on all 3 OSes). Codeberg mirror recorded under Waiting on the maintainer.
  - CI: green (`verify` `47687459966`, 6/6 jobs: `ubuntu-latest`, `macos-latest`, `windows-latest`, `watch (stable)`, `watch (beta)`, `miri`).

- [x] **P0.2 · `xtask`, CI on three operating systems, and `cargo-deny`** · Depends on: P0.1
  - [x] `xtask/` with `verify`, `check-run` (run cases from
        `[package.metadata.course]`, each with a timeout and an output cap)
        and `check-book` (slug agreement across directory, package, chapter,
        summary and URL; every `{{#include}}` resolves; then `mdbook build`
        and an internal link and anchor check). `.cargo/config.toml` adds the
        `cargo xtask` alias.
  - [x] `.github/workflows/verify.yml`: `cargo xtask verify` on
        `ubuntu-latest`, `macos-latest` and `windows-latest` (blocking), a
        non-blocking job on latest stable and beta, and the pinned nightly
        (`Q-11`) for Miri on lessons that use `unsafe`. A weekly `audit.yml`
        runs `cargo deny check advisories` and, from Phase W, `pnpm audit`.
  - [x] `deny.toml` with the license policy and the `Q-3` allowlist (an
        unlisted crate fails).
  - [x] Self-tests for `check-run` and `check-book` in `xtask`'s own tests.
  - Evidence: `84c3229` — zero-dependency `xtask` (`std`-only JSON/TOML parsers, process cap/timeout runner, HTML link/anchor checker); `cargo xtask verify` passed all 9 gates including 17/17 `xtask` unit tests and `cargo deny --locked check` (`advisories ok, bans ok, licenses ok, sources ok`); nightly pinned to `nightly-2026-12-06` (`Q-11`).
  - CI: green (`verify` `47687459966`, 6/6 jobs).

- [x] **P0.3 · Compiler-error checker and message capture** · Depends on: P0.2
  - [x] `cargo xtask check-compile-fail`: compiles every
        `lessons/*/compile_fail/EXXXX-*.rs` with the pinned `rustc`,
        `--edition 2024` and `--error-format=json`, and fails unless
        compilation fails with the file's error code as the first error.
  - [x] `cargo xtask capture-errors`: writes each example's rendered message
        to a file the chapter includes, so chapters never hold hand-typed
        compiler output; `check-book` fails if a capture is stale.
  - [x] Self-tests: a file that compiles, and a file that fails with a
        different code, are both reported.
  - Evidence: `84c3229` — `xtask/src/compile_fail.rs` passes 4/4 self-tests (matching code, compiling file rejected, wrong code rejected, stale capture rejected) and verified `lessons/01-hello-world/compile_fail/E0423-missing-bang.rs` + `.txt` identically across Linux, macOS, and Windows.
  - CI: green (`verify` `47687459966`, 6/6 jobs).

- [x] **P0.4 · Exercise and quiz checkers** · Depends on: P0.2
  - [x] The separate `exercises/` workspace (AGENTS.md section 11) and
        `cargo xtask check-exercises`: every starter compiles and fails its
        tests (or, for a "why does this not compile?" exercise, fails with
        its stated code); every solution, copied over its starter in a
        scratch directory, passes with no warnings or lints; the statement in
        the starter matches the chapter word for word.
  - [x] The quiz format (`quizzes/NN-slug.toml` plus snippets) and
        `cargo xtask check-quizzes`, which compiles and runs every snippet and
        compares the result with the stated answer (output, compile error
        code, or panic).
  - [x] Self-tests: a starter that already passes, a solution that fails, and
        a quiz with a wrong key are each reported.
  - Evidence: `84c3229` — `exercises/Cargo.toml`, `xtask/src/exercises.rs` (3/3 self-tests including clippy-lint rejection, compile-fail exercise, and `target/` glob regression test), and `xtask/src/quizzes.rs` (output/compile/panic self-tests) all pass under `cargo xtask verify`.
  - CI: green (`verify` `47687459966`, 6/6 jobs).

- [x] **P0.6 · Lesson 1, finished to the definition of done, as the reference** · Depends on: P0.3, P0.4, P0.5
  - [x] `lessons/01-hello-world`, its tests, run case, the `E0423` example,
        three exercises with solutions, a quiz, the chapter and glossary
        entries, meeting every item of the
        [definition of done](#definition-of-done-for-a-lesson).
  - [x] Read through it as a complete beginner on each OS's terminal (the
        maintainer's Mac locally; Linux and Windows through CI logs and the
        built book), and fix anything that assumes knowledge the reader does
        not have.
  - [x] Record in AGENTS.md anything lesson 1 taught us about the
        conventions, so lessons 2-64 copy a proven shape.
  - Evidence: `84c3229` — verified locally on macOS (`cargo run -p l01-hello-world`, `cargo test -p l01-hello-world`, all 3 exercises inside `exercises/`, built `book/chapters/01-hello-world.html`) and inspected Linux (`146202124279`) and Windows (`146202124373`) CI logs (`verify` `47687459966`, all 9 gates passing identically across all three OSes). Updated `AGENTS.md` sections 8, 9, 11, 17, and 18 with proven Lesson 1 conventions and pitfalls.
  - CI: green (`verify` `47687459966`, 6/6 jobs).
