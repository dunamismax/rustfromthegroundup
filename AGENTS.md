# Working on Rust From The Ground Up

The working manual for every coding agent, and every person, who changes this
repository. Read it before you change anything, then read **Now** in
[BUILD.md](BUILD.md). `BUILD.md` says what to build and records where work
stands; this file says how to work. When they disagree about what to build,
`BUILD.md` wins. When they disagree about how to work, this file wins.

> **No AI attribution, ever.** Commit messages, tags, release notes, code,
> comments, docs and file headers never mention Claude, Anthropic, ChatGPT,
> OpenAI, Gemini or any other AI tool. No `Co-Authored-By` trailers, no
> "Generated with ..." lines, no tool signatures. Use the configured git
> identity and never change git config. Re-read every commit message before
> committing and remove anything your tooling added by default.

Contents:

1. [What this project is](#1-what-this-project-is)
2. [Session workflow](#2-session-workflow)
3. [What you decide, and what needs the maintainer](#3-what-you-decide-and-what-needs-the-maintainer)
4. [Git](#4-git)
5. [Layout](#5-layout)
6. [Source of truth](#6-source-of-truth)
7. [Verification](#7-verification)
8. [Lesson conventions](#8-lesson-conventions)
9. [Chapter conventions](#9-chapter-conventions)
10. [Compiler-error examples](#10-compiler-error-examples)
11. [Exercises and solutions](#11-exercises-and-solutions)
12. [Quizzes](#12-quizzes)
13. [Adding a lesson](#13-adding-a-lesson)
14. [Dependencies](#14-dependencies)
15. [The website](#15-the-website)
16. [Things to avoid](#16-things-to-avoid)
17. [Pitfalls](#17-pitfalls)
18. [Toolchain](#18-toolchain)
19. [Context7 documentation lookup](#19-context7-documentation-lookup)
20. [Keeping this file current](#20-keeping-this-file-current)

---

## 1. What this project is

A free, progressive Rust course for people who have never written Rust, and
for some who have never programmed at all. Learners will take it at
`https://rustfromthegroundup.com`, with the same lessons published as an mdBook
mirror on GitHub Pages. It is the sister course to
[C From The Ground Up](https://github.com/dunamismax/c-from-the-ground-up)
(`../c-from-the-ground-up` on the maintainer's machine), and it must be at
least as good: same care, same honesty, more checking.

Core idea: **every lesson is a small, readable, runnable Rust program, and the
comments are the lesson.** The chapter adds a prose overview and embeds the
full source. On top of what the C course does, every lesson here also has:

- **tests** that check what its comments say the program does;
- **compiler-error examples**: small files that must fail to compile with a
  stated error code, checked in CI ([section 10](#10-compiler-error-examples));
- **self-checking exercises**: Cargo packages with a starter file and tests,
  plus worked solutions ([section 11](#11-exercises-and-solutions));
- **quizzes** whose answer key is produced by the compiler and the program, so
  it can never be wrong ([section 12](#12-quizzes)).

Priorities, in order:

1. **Correct.** Code compiles without warnings or Clippy lints, its tests pass,
   and it does what the comments say. A wrong comment is a bug.
2. **Clear to a beginner.** A lesson uses only what earlier lessons taught, or
   explains a new idea where it first appears. Prefer plain code to clever
   code. An iterator chain does not appear before lesson 34 teaches iterator
   adapters.
3. **Good habits from day one.** Handle errors instead of panicking on bad
   input, prefer `expect("why this cannot fail")` to bare `unwrap()`, keep
   `unsafe` out of every lesson before Part 7, and say why when a lesson takes
   a shortcut for teaching.
4. **Stable.** People will link to lesson URLs, package names and book pages.
   Once a lesson is published, do not rename or move it without a decision
   recorded in BUILD.md.

**Status: in development.** Nothing is published yet. BUILD.md's **Now** says
what to build next.

## 2. Session workflow

BUILD.md's **How to keep this file** is the full procedure. In short:

1. **Orient.** Read **Now** in BUILD.md, then run `git status --short --branch`
   and `git log -5 --oneline`. Other sessions may work in this checkout and
   leave uncommitted changes: leave changes you did not make alone. Once CI
   exists, check `gh run list --limit 3`; a red run is the session's first job.
2. **Choose.** The maintainer's request in chat comes first. Otherwise take
   **Next step**. When sessions run in parallel, claim the step under
   **In progress** before you start, and stay out of files another claim
   covers.
3. **Build and verify.** Check the change through its real entry point, not
   only the tests:
   - a lesson: `cargo run -p <package>` with valid input, garbage and EOF if it
     reads input, then its tests, its compiler-error examples and its exercises
   - a chapter: `mdbook serve` and read the page (and the site page once the
     site exists)
   - the site: open the page in a browser against `node build`, in both themes
     and at phone width when the layout changes
   When you fix a bug, first add a test that fails without the fix. Then run
   `cargo xtask verify`.
4. **Record.** Tick the BUILD.md item in the same commit, with an `Evidence:`
   line (commit and the checks actually run), or leave it unticked with a
   `Remaining:` line. Update **Now** and prepend a handoff entry.
5. **Finish.** Review `git diff` and `git status`, new files included. Commit
   only your own paths (`git commit -- <paths>`), then push `main`.

## 3. What you decide, and what needs the maintainer

Decide it yourself, and record anything a later session would wonder about in
BUILD.md (a new `D-n` only for product decisions; tooling choices go in the
handoff entry):

- code structure, the `xtask` checks, tests, CI and tooling;
- lesson code and prose that follow the conventions below and the curriculum
  in BUILD.md;
- splitting, adding or rewording unticked BUILD.md steps when real work calls
  for it;
- an open question (`Q-n`) with a stated default: build with the default and
  say so.

Ask the maintainer in chat, and do not act until they answer:

- changing a settled decision (`D-n`) or the curriculum's part structure;
- renaming or moving a **published** lesson, package, chapter or URL;
- a crate not on the allowlist ([section 14](#14-dependencies)), or a change to
  the site's stack;
- tagging a release, deploying to production, buying or changing domains or
  DNS, creating accounts or OAuth apps, changing GitHub repository settings,
  and anything that costs money;
- deleting unfinished BUILD.md steps, lowering a "Done when", or weakening a
  check (lint levels, test assertions, the compiler-error checker).

A step that needs a person (buying the domain, a screen-reader pass) never
blocks other work. Do everything up to that point, write the exact remaining
instruction under **Waiting on the maintainer** in BUILD.md's Now, and move on.
Never tick a box that is not really done.

## 4. Git

- **`main` only.** Never create branches, worktrees or pull requests, and never
  force-push. Commit directly to `main` and push with `git push origin main`.
  Once the Codeberg mirror exists (`Q-7`), `origin` has two push URLs and one
  push updates both. Both are public.
- **No AI attribution** (see the top of this file).
- Run `cargo xtask verify` before every commit that touches code, and do not
  commit if it fails. A commit that changes only Markdown outside
  `src/chapters/` needs no test run.
- Check `git status` for stray files before committing. Never commit `target/`,
  `book/` or site build output; `.gitignore` covers them.
- Messages: a short imperative summary line, then a brief body saying what
  changed and why, naming the BUILD.md step (`P1.3`) where there is one.
- When you find work you are not doing now, add it to BUILD.md (a step or the
  Ideas inbox), never only in chat or a commit message.

## 5. Layout

Target layout. Directories appear as the BUILD.md steps that create them land;
the step is named after each entry.

```text
rustfromthegroundup/
├── AGENTS.md, BUILD.md, README.md, CHANGELOG.md, CONTRIBUTING.md, SECURITY.md, LICENSE
├── Cargo.toml                    root workspace: lessons/*, xtask; [workspace.lints]; [workspace.dependencies] (P0.1)
├── Cargo.lock                    committed; every command runs with --locked
├── rust-toolchain.toml           pinned stable toolchain + rustfmt, clippy (P0.1)
├── .cargo/config.toml            `cargo xtask` alias (P0.2)
├── clippy.toml, rustfmt.toml     lint and format settings, each setting commented with why (P0.1)
├── deny.toml                     cargo-deny: licenses, advisories, the crate allowlist (P0.2)
├── lessons/
│   └── NN-slug/                  one Cargo package per lesson, named lNN-slug (l01-hello-world)
│       ├── Cargo.toml
│       ├── src/main.rs           the lesson: a runnable program whose comments teach (most lessons)
│       ├── src/lib.rs, src/*.rs  only where the lesson teaches modules or a library (lesson 27 on)
│       ├── tests/                integration tests, where the lesson teaches them or needs them
│       └── compile_fail/         EXXXX-short-name.rs: code that must fail with that error code (section 10)
├── exercises/                    a SEPARATE Cargo workspace, so failing starters never break the root build (P0.4)
│   ├── Cargo.toml
│   └── NN-slug/M-short-name/     one package per exercise: src/lib.rs (starter, todo!()) + tests/check.rs
├── solutions/NN-slug/M-short-name.rs   worked solution for each exercise, replacing the starter's src/lib.rs
├── quizzes/NN-slug.toml          quiz questions for a lesson; each points at a snippet in quizzes/NN-slug/ (section 12)
├── xtask/                        the course's own checks: verify, check-compile-fail, check-exercises, check-quizzes, ... (P0.2)
├── book.toml, src/               the mdBook: SUMMARY.md, index.md, setup.md, glossary.md, chapters/NN-slug.md (P0.5)
├── book-theme/                   book-only script and style: a link on every page to the same lesson on the site (Phase W)
├── site/                         the course website (Phase W; section 15)
├── assets/images/                screenshots used by README.md (Phase W)
└── .github/                      workflows (verify, deploy book, audit) and issue forms (P0.2, Phase W)
```

Paths contain **no spaces** (`D-6`). Lesson numbers are zero-padded
everywhere: directory `lessons/07-strings`, package `l07-strings`, chapter
`src/chapters/07-strings.md`, URL `/lessons/07-strings`. The slug is the same
string in all four places, and the xtask checks that.

## 6. Source of truth

The files under `lessons/` are the **only** place lesson code lives. Chapters
embed them with mdBook's include, which works here because paths have no
spaces:

````markdown
## Full Source

```rust,noplayground
{{#include ../../lessons/07-strings/src/main.rs}}
```
````

- Never paste lesson code into a chapter. Short illustrative snippets in the
  prose are fine; when the prose discusses a line of the lesson, copy that line
  (or use an `ANCHOR:` include) so it cannot drift silently.
- The website reads the same chapters and resolves the same `{{#include}}`
  lines at build time. There is no sync script and no second copy anywhere
  (an improvement on the C course, whose paths had spaces).
- The prose above `## Full Source` is written by hand. It mirrors the lesson's
  comments but is not generated. When you change what a lesson teaches, update
  the prose, the quiz and the exercises in the same commit.
- `cargo xtask check-book` fails if a chapter includes a missing file, a lesson
  has no chapter or more than one, a chapter is missing from `src/SUMMARY.md`,
  or a slug differs between directory, package, chapter and summary.

## 7. Verification

`cargo xtask verify` is the full local gate and runs what CI runs (lands in
`P0.2`; until then run the pieces by hand):

```sh
cargo xtask verify               # everything below, in order
cargo fmt --all --check          # rustfmt, root workspace and exercises
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked  # every lesson's unit, integration and doc tests
cargo xtask check-compile-fail   # every compile_fail/*.rs fails with its stated error code (section 10)
cargo xtask check-exercises      # starters compile and fail their tests; solutions pass them (section 11)
cargo xtask check-quizzes        # every quiz answer matches what rustc and the program actually do (section 12)
cargo xtask check-run            # runs every lesson binary with its canned stdin/args and checks the output it promises
cargo xtask check-book           # slugs, includes, SUMMARY.md, then mdbook build and an internal link check
cargo deny check                 # licenses, advisories, the crate allowlist
cargo xtask site-verify          # site: pnpm install --frozen-lockfile, check, lint, test, build (Phase W)
```

Extra checks, run when the change calls for them:

```sh
cargo +nightly-<pinned> miri test -p <package>   # Part 7 lessons and any lesson with unsafe code (section 18)
cargo xtask fuzz <target>                        # the parser lessons' fuzz targets (Part 8, lesson 63)
cargo xtask check-msrv                           # the course builds on the oldest toolchain it claims (if Q-4 sets one)
```

CI (`.github/workflows/verify.yml`) runs `verify` on **Linux, macOS and
Windows**, because learners use all three and Rust supports all three
natively. A job on the latest stable and beta toolchains runs the same checks
without blocking, so a new compiler that changes an error code or adds a lint
is seen weeks before it matters ([section 18](#18-toolchain)).

What `check-run` does: each lesson's `Cargo.toml` carries
`[package.metadata.course]` with its run cases (stdin, arguments, expected
output fragments, expected exit status). The xtask runs the built binary for
each case with a timeout and an output cap. **A lesson that reads input needs
cases for valid input, garbage and EOF**, and must never hang or panic on them.

## 8. Lesson conventions

`lessons/01-hello-world` (`P0.6`) is the reference every lesson follows. Copy
its shape.

- **Header.** The file opens with an inner doc comment:

  ```rust
  //! # Lesson 7: Strings
  //!
  //! Part 1: First Steps. First published 2027-01-15.
  //!
  //! One paragraph saying what this lesson teaches and what you will build.
  //!
  //! Run it with: `cargo run -p l07-strings`
  ```

  The publication date never changes after release; git records later edits.
- **Body.** A `// --- LESSON START ---` banner, then the lesson: explanatory
  comments interleaved with code, in reading order. Then
  `// --- LESSON END ---`, a `KEY TAKEAWAYS` comment block, and the
  `#[cfg(test)] mod tests` block. Comments introduce each new term in
  **UPPERCASE** the first time (`OWNERSHIP`, `BORROW`), and every such term goes
  in `src/glossary.md`.
- **Keep `main` thin.** Put the logic the lesson teaches in small functions
  that `main` calls, so tests can call them. Lessons that read input take
  `impl BufRead` (once lesson 6 has taught reading input) so tests can feed
  them text without a terminal.
- **Tests are part of the lesson.** From lesson 1, every lesson ends with tests
  for the claims its comments make. Lessons before 39 (which teaches testing)
  keep tests simple and say in one comment line what `#[test]` and
  `assert_eq!` do; lesson 39 then explains them properly.
- **Lints.** The root `Cargo.toml` sets `[workspace.lints]`: `unsafe_code =
  "forbid"` for every lesson (only the lessons that teach `unsafe`, 54-56 and
  62, override it in their own `Cargo.toml`, with a comment), Rust warnings denied in CI, and Clippy's
  default set plus the curated `pedantic` lints enabled in `[workspace.lints.clippy]`
  (with thresholds and `doc-valid-idents` in `clippy.toml`). Never silence a lint
  with `#[allow]` in a lesson unless the lesson is about that lint; then say why in a
  comment next to it.
- **Errors.** Before lesson 23 (`Result` and `?`), lessons handle a bad parse
  with `match` and a clear message, or with `expect` and a comment saying why
  it cannot fail. After lesson 23, no lesson panics on bad input or a missing
  file; panics are for broken invariants, and the comment says which.
- **Style.** `rustfmt` defaults (with only the settings in `rustfmt.toml`),
  `snake_case` functions and variables, `CamelCase` types. Source files are
  UTF-8 but lesson prose and comments stay plain ASCII except where a lesson
  teaches Unicode (lesson 7), so every terminal shows them correctly. LF line
  endings with a trailing newline (`.gitattributes` enforces LF on Windows
  checkouts).
- **Platforms.** Every lesson runs on Linux, macOS and Windows unless its
  metadata says otherwise and the chapter says why (`platform = "unix"` is for
  a lesson whose point is a Unix API; none is planned). Run instructions use
  `cargo run -p ...`, which is the same on all three.
- **Edition and toolchain.** Rust 2024 edition (`D-4`), the pinned stable
  toolchain. A lesson never needs nightly; lessons 62 and 63 teach the two
  tools that do (Miri and cargo-fuzz) and say how to install nightly for them.

## 9. Chapter conventions

Each `src/chapters/NN-slug.md` contains, in order:

1. `# Lesson N: Title`, matching the lesson header.
2. A callout: `> **What you'll learn:** ...`, a `>` line, then
   `> **Before you start:** ...` naming the lessons it builds on.
3. The prose overview in `##` sections, mostly drawn from the lesson's
   comments. When the prose discusses a line of code, show it.
4. `## When the compiler says no`: each compiler-error example, its error
   code, the exact message the pinned toolchain prints (captured by
   `cargo xtask capture-errors` to `compile_fail/EXXXX-*.txt` and embedded with
   `{{#include}}`, never typed by hand), and the fix. Lessons with no
   compiler-error example leave this section out.
5. `## Full Source`, then the `{{#include}}` of every lesson file.
6. `## Run It`: the `cargo run -p ...` command, what to type, and what you
   should see. One command works on every platform.
7. `## Check Yourself`: `<!-- course:quiz NN-slug -->`, rendered from
   `quizzes/NN-slug.toml` by the site and by `cargo xtask mdbook-preprocess`.
8. `## Try It Yourself`: for each exercise, a `### Exercise M: Title` heading
   and the exact statement text matching `exercises/NN-slug/M-short-name/src/lib.rs`,
   followed by `<!-- course:exercise NN-slug/M-short-name -->` so the mdBook
   preprocessor appends the `cargo test`/`cargo check` command and collapsible
   worked solution from `solutions/NN-slug/M-short-name.rs`.

## 10. Compiler-error examples

Rust's compiler errors are the best teacher in the language, so the course
shows them on purpose and checks them like code.

- Each example is `lessons/NN-slug/compile_fail/EXXXX-short-name.rs`: a
  complete, standalone program with a comment at the top saying what is wrong
  and what the fix is. It uses only the standard library.
- `cargo xtask check-compile-fail` compiles each file with the pinned `rustc`
  and `--error-format=json`, and fails unless compilation fails **and** the
  first error's code is the one in the file name. A file that compiles, or
  fails with a different code, is a broken lesson.
- **Do not use doctest `compile_fail` for this.** On stable Rust a
  `compile_fail` doctest passes for any error at all; checking the error code
  needs nightly (see the rustdoc docs). The xtask is how this course checks
  the code on stable.
- Chapters quote the message text captured from the pinned toolchain by
  `cargo xtask capture-errors`. Message wording changes between Rust releases;
  error codes almost never do. Tests assert on codes, never on wording, and a
  toolchain bump recaptures the text ([section 18](#18-toolchain)).

## 11. Exercises and solutions

Every lesson ends with three exercises (`D-8`), and each one checks itself.

- `exercises/NN-slug/M-short-name/` is a library package (named
  `xNN-M-short-name`) in the separate `exercises/` workspace. `src/lib.rs` is
  the **starter**: it opens with `//! # Exercise M: Title` followed by the
  exercise statement as `//!` doc comments, word for word as under
  `### Exercise M: Title` in the chapter, and function signatures whose bodies
  are `todo!()`. `tests/check.rs` holds the tests that define "done", written
  so their failure messages help ("expected 3 words, got 4: did you count the
  spaces?").
- `solutions/NN-slug/M-short-name.rs` is the worked solution: a complete
  replacement for the starter's `src/lib.rs`, with comments that explain why,
  not just what. A solution uses only what the course has taught up to that
  lesson.
- `cargo xtask check-exercises` proves both directions for every exercise: the
  starter compiles and its tests **fail**, and the solution, copied over the
  starter in an isolated scratch directory, **passes** them with no warnings or
  Clippy lints. It also checks that the heading and statement in `lib.rs` match
  the chapter word for word.
- An exercise that asks "why does this not compile?" uses lowercase `eXXXX` in
  its directory and package name (e.g. `3-e0423-fix-macro` ->
  `x01-3-e0423-fix-macro`), ships a starter that does not compile and a
  test-free package, and has the fixed code as its solution; learners verify it
  with `cargo check -p xNN-M-eXXXX-short-name`.
- Learners run `cargo test -p xNN-M-short-name` inside `exercises/`. The site
  and the mdBook preprocessor show each exercise, its command and (closed) its
  solution.

## 12. Quizzes

Each lesson has a short quiz (3 to 6 questions) in `quizzes/NN-slug.toml`.
Every question points at a snippet in `quizzes/NN-slug/` and asks one of:

- **"What does this print?"**: the answer key is the snippet's real output;
- **"Does this compile?"**: the key is yes, or no with the error code;
- **"Does this panic?"**: the key is yes or no, and where.

The quiz file states the expected answer and a one-paragraph explanation.
`cargo xtask check-quizzes` compiles and runs every snippet and fails if the
stated answer is not what actually happens. Wrong options should be the
mistakes beginners really make, and each explanation says why the tempting
wrong answer is wrong.

## 13. Adding a lesson

1. Take the next lesson from the curriculum in BUILD.md. Its number, slug,
   part and scope are fixed there; change them only through BUILD.md.
2. Create `lessons/NN-slug/` with `Cargo.toml` (package `lNN-slug`,
   `edition.workspace = true`, `lints.workspace = true`, run cases in
   `[package.metadata.course]`) and `src/main.rs` following section 8.
3. Add its compiler-error examples, exercises with solutions, and quiz.
4. Write `src/chapters/NN-slug.md` (section 9), add it to `src/SUMMARY.md`,
   and add its new UPPERCASE terms to `src/glossary.md`.
5. If it uses a crate, the crate must already be on the allowlist and in
   `[workspace.dependencies]`; use `workspace = true` in the lesson.
6. Run `cargo xtask verify`, read the chapter in `mdbook serve`, and run the
   lesson by hand with good input, garbage and EOF.
7. Tick the lesson in BUILD.md's curriculum and commit everything together.

The **definition of done for a lesson** is the checklist under "Definition of
done" in BUILD.md. A lesson missing any part of it is not done.

## 14. Dependencies

- **Parts 1 to 4 use only the standard library.** Those lessons run in the
  Rust Playground and teach the language itself, not a crate's API.
- **From Part 5 on**, lessons may use crates on the allowlist in `deny.toml`
  and BUILD.md (`Q-3`), each pinned exactly in `[workspace.dependencies]`.
  The lesson that first uses a crate explains what it is, why it is used
  instead of hand-written code, and how to read its documentation on docs.rs.
- A new crate needs the maintainer's yes, a `deny.toml` entry, and a line in
  BUILD.md saying which lesson needs it and why.
- `xtask` and `site/` are tooling, not lessons; they may use what they need,
  pinned exactly, with licenses checked by `cargo deny` and `pnpm notices`.

## 15. The website

`site/` holds the SvelteKit 3 app for `https://rustfromthegroundup.com`, adapted
from the C course's `site/` at `c035edf` (`D-3`). Commands run from `site/` with
Node `26.13.1` (`site/.node-version`) and pnpm `12.18.0` (`packageManager`):

```sh
pnpm install --frozen-lockfile
pnpm run dev        # dev server (reloads chapter/lesson edits on refresh)
pnpm run check      # svelte-kit sync && svelte-check
pnpm run lint       # prettier --check . && eslint .
pnpm test           # Vitest unit + real-course content pipeline tests
pnpm run build      # adapter-node production build (prerenders all 64 lessons, OG PNGs, zips, search)
pnpm run test:e2e   # Playwright E2E + axe-core WCAG 2.2 AA (both themes) + CSP against `node build`
```

From the repository root, `cargo xtask site-verify` runs `install`, `check`,
`lint`, `test` and `build`, and `cargo xtask verify` runs it as step 10/10
(the 3-OS Rust CI jobs pass `--skip-site` while the dedicated blocking `site`
CI job runs `cargo xtask site-verify` and `pnpm run test:e2e`).

Conventions:

- **SvelteKit 3, not 2.** No `svelte.config.js`; options go in
  `sveltekit({...})` in `vite.config.ts`. Import `#lib/...` with the `.js`
  extension; `$lib` is gone. Environment variables come from `src/env.ts`.
- **Svelte 5 runes only**: `$props`, `$state`, `$derived`, `$effect`,
  snippets. No `export let`, no `$:`, no legacy stores.
- **Tailwind CSS 4 is configured in CSS** (`src/app.css`, `@theme` tokens);
  there is no `tailwind.config.js`. Use token utilities, not raw colors. Any
  text drawn inside the dark code chrome (`bg-code` / `bg-code-bar`) must use
  code tokens (`text-code-ink`, `text-code-muted`, `text-code-danger`), never
  light-mode surface tokens like `text-danger`.
- **Course content stays in git.** `site/src/lib/server/content/` reads
  `src/SUMMARY.md`, `src/index.md`, `src/glossary.md`, `src/chapters/*.md`,
  `lessons/`, `exercises/`, `solutions/` and `quizzes/` at build time and never
  copies them. Lesson pages, 65 OG PNGs, 65 `.zip` archives and
  `/search-index.json` are prerendered.
- **Rust Playground (`Q-10`).** Full commented lessons exceed `play.rust-lang.org`'s
  URL length limit (HTTP 414 on `?code=`), so `RunInPlayground.svelte` POSTs
  the lesson source to `https://play.rust-lang.org/meta/gist` (CORS-enabled)
  and opens `version=stable&mode=debug&edition=2024&gist=<id>`.
- **Accessibility and CSP are tested.** `a11y.e2e.ts` runs axe-core WCAG 2.2 AA
  in both themes across all route kinds and interactive states; `csp.e2e.ts`
  asserts zero CSP violations and allows `https://play.rust-lang.org` in
  `connect-src`.
- **No accounts at 1.0 (`Q-5`).** Progress is stored in `localStorage`
  (`rftgu-progress`) with `RFTGU1:` export/import transfer codes; `/healthz` is
  a database-free liveness probe.
- **Production** is the maintainer's shared host `ubuntu-vm`. Follow the host
  contract (`docs/web-platform.md` in the maintainer's `ubuntu-vm-backup`
  repository), check `ss -ltn` and `/etc/caddy/sites` on the host before
  choosing a port, never touch another site's files, and deploy only when the
  maintainer asks.

## 16. Things to avoid

- Do not copy text, examples or exercise ideas from other Rust books or
  courses, including the official Rust book, Rust by Example and Rustlings.
  Read them to check facts; write everything here from scratch. Familiar
  topics are fine; familiar programs (a guessing game, `minigrep`) are not.
- Do not teach a feature before its lesson. A lesson 12 example must not use
  traits or iterator adapters to look tidy.
- Do not hide errors to make a lesson shorter. If a lesson uses `unwrap()` or
  `expect()`, the comment says why it cannot fail or why the shortcut is
  acceptable here.
- Do not weaken a check to make a change pass: lint levels, test assertions,
  run cases, the compiler-error checker and the exercise checker stay as
  strict as they are. Turn a lint off only in `clippy.toml` or `Cargo.toml`,
  with a comment saying why it does not fit teaching code.
- Do not hand-edit captured compiler messages in chapters; recapture them.
- Do not use the Rust logo or imply endorsement by the Rust Foundation or the
  Rust Project (`Q-6`). Ferris may appear only under its own license terms,
  recorded in `licenses/` before first use.

## 17. Pitfalls

Mistakes that cost time in the sister projects, and the Rust ones this course
will hit:

- **`compile_fail` doctests pass for the wrong error on stable.** See
  [section 10](#10-compiler-error-examples); use the xtask.
- **Error wording changes between Rust releases.** Assert on error codes, and
  recapture chapter text on every toolchain bump.
- **Green on macOS, red on Windows or Linux.** Path separators, `\r\n` from
  stdin on Windows, and file permissions differ. Trim input with `trim()` (not
  `trim_end_matches('\n')`), build paths with `Path::join`, and let CI's
  Windows job be the judge; never mark a lesson done on one OS's run alone.
- **`.gitignore` drops fixtures with build-output names.** In the C course,
  fuzz seeds named `*.map` were silently left out of a commit. After adding
  files, check `git status --short --ignored <dir>`.
- **`curl | grep -q` under `pipefail`** fails when `grep` exits early (curl
  error 23). Fetch the page in full, then match.
- **A port that is free on a Mac is not free on the server.** Check the host
  before choosing one, and record it in BUILD.md.
- **The exercises workspace is separate.** `cargo test --workspace` at the root
  does not see it; the xtask runs it from `exercises/`. Do not add exercises to
  the root workspace to "fix" that: their starters fail on purpose. Keep
  `exercises/Cargo.toml` matching only numbered lesson folders
  (`members = ["[0-9][0-9]-*/*"]`, `exclude = ["target"]`), never `members = ["*/*"]`:
  running `cargo test` inside `exercises/` creates `exercises/target/debug`, which
  `*/*` would mistake for a workspace member on the next Cargo command.
- **Do not share a `--target-dir` between starter and solution scratch builds.**
  Copying a solution over a starter within the same second can share the same
  mtime fingerprint in Cargo and silently re-run the starter's compiled binary;
  each scratch build keeps its own isolated temporary target directory.
- **Standard-library paths in captured `rustc` diagnostics differ by OS and
  whether `rust-src` is installed.** Keep `"rust-src"` in `rust-toolchain.toml`
  (and in the `watch` CI job) so every machine renders the same standard-library
  note snippets, and let `cargo xtask capture-errors` strip the sysroot prefix
  and normalize `\` to `/` so captured `.txt` files never leak local paths.
- **Windows has a 32,767-character command-line limit (`os error 206`).**
  Passing all 300+ files in `exercises/` to a single `cargo fmt --all` or
  `rustfmt` invocation fails on Windows once the workspace grows past ~160
  exercise packages. Check `exercises/` and `solutions/` in bounded `rustfmt`
  batches using relative paths from the repo root (skipping any `target/`
  directory).
- **Prebuilt Linux `cargo-fuzz` binaries default to `x86_64-unknown-linux-musl`.**
  `taiki-e/install-action` installs a statically linked musl `cargo-fuzz`, which
  bakes `x86_64-unknown-linux-musl` in as its default `--target` — breaking
  AddressSanitizer and failing to find `std` on `ubuntu-latest`. Always pass
  `--target <host>` queried from `rustc +<toolchain> -vV` when invoking
  `cargo fuzz run`.

## 18. Toolchain

| Tool | Version | Where pinned |
| --- | --- | --- |
| Rust (rustc, cargo, rustfmt, clippy) | `1.99.1` (stable), Rust 2024 edition | `rust-toolchain.toml`, `Cargo.lock` (`--locked`) |
| Nightly (Miri and cargo-fuzz only) | `nightly-2026-12-06` (`Q-11`) | `.github/workflows/verify.yml` and `xtask` |
| mdBook | `0.5.4` | `.github/workflows/verify.yml`, `deploy.yml` and AGENTS.md |
| cargo-deny | `0.20.2` | `.github/workflows/verify.yml`, `audit.yml` and AGENTS.md |
| Node, pnpm (site only) | `26.13.1`, `12.18.0` | `site/.node-version`, `site/package.json` (Phase W) |
| PostgreSQL (site, only if accounts are built) | 18 | host cluster on `ubuntu-vm` |

**Toolchain bumps are deliberate** (`D-5`): after a new stable release has been
out for two weeks, bump `rust-toolchain.toml`, run `cargo xtask verify`, run
`cargo xtask capture-errors` and review every changed chapter message, fix new
lints, and commit it all as one change. The non-blocking latest-stable CI job
says when a bump is due.

## 19. Context7 documentation lookup

Use Context7 whenever you work with a library, framework or tool, including
familiar ones: the standard library's newer APIs, Cargo, rustdoc, mdBook,
clap, serde, tokio, Miri, cargo-fuzz, SvelteKit 3, Svelte 5, Tailwind CSS 4.
A course must not teach an outdated API. Prefer Context7 to web search for
library docs.

1. Call `resolve-library-id` with the library name and topic unless an exact
   `/org/project` ID is known.
2. Pick the best match by exact name, description, source reputation and
   benchmark score.
3. Call `query-docs` with a specific question; query distinct concepts
   separately.
4. Write the lesson from the fetched documentation, and check every claim by
   running code.

## 20. Keeping this file current

When a change makes something here wrong (a path, a command, a check, a
convention), fix this file in the same commit. Add to it when you find a
durable convention, a verified command or a recurring pitfall. Status,
results and plan changes go in BUILD.md, not here.
