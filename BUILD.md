# Rust From The Ground Up build tracker

What needs to be built, from an empty repository to `v1.0.0` (64 lessons, the
website and the book), and where work stands. Start with **Now**, then read
[AGENTS.md](AGENTS.md) for how to work. The [phase overview](#phase-overview)
gives the order, the [curriculum](#the-curriculum) fixes what each lesson
teaches, and every open step has a concrete "Done when".

**Finished work is not kept here.** Once a step or phase is done and its record
is complete (`Evidence:`, `CI:`, and `Deployed:` where it applies), move it
word for word to `docs/build-history.md` (created by `P0.1`), with older
handoff entries. Agents do not read that file during normal work.

**Jump to:** [Now](#now) · [The 1.0 product](#the-10-product) ·
[How to keep this file](#how-to-keep-this-file) ·
[Settled decisions](#settled-decisions) · [Open questions](#open-questions) ·
[Phase overview](#phase-overview) · [The curriculum](#the-curriculum) ·
[Definition of done](#definition-of-done-for-a-lesson) ·
[Phase 0](#phase-0--foundation-checks-and-the-reference-lesson) ·
[Phases 1-4](#phase-1--parts-1-and-2-first-steps-and-ownership) ·
[Phase W](#phase-w--rustfromthegroundupcom) ·
[Release checklist](#10-release-checklist) · [Ideas inbox](#ideas-inbox) ·
[Handoff log](#handoff-log)

## Now

| | |
| --- | --- |
| **Current phase** | [Phase 4](#phase-4--parts-7-and-8-under-the-hood-and-the-toolsmith-path): `P4.2` (Lessons 59-63) verified green on 3-OS + Miri + Linux `fuzz` CI (`verify` `48448349736` on `74f9972`) and archived to `docs/build-history.md`; `P4.3` (Capstone, Lesson 64: `64-capstone-key-value-store`) and `P4.4` (whole-course review across all 64 lessons, 27 C-course bridge links, 30th compile-fail example, glossary & title normalization) are complete and verified locally 9/9 + `cargo xtask fuzz kv_log 20000`, awaiting final 3-OS + Miri + Linux `fuzz` (`parse_ini` + `kv_log`) CI to archive `P4.3`/`P4.4`, close Phase 4, and start **`W1`** (website pipeline). `P0.5` waits only on the GitHub Pages repo setting. |
| **Next step** | Confirm 3-OS `verify.yml` + `miri` + Linux `fuzz` (`parse_ini` and `kv_log`) green on `main`, tick/archive `P4.3` and `P4.4`, close Phase 4, and begin **`W1`** (`site/` copied and adapted from `../c-from-the-ground-up/site/`). |
| **In progress** | None. |
| **Waiting on the maintainer** | None of these blocks closing Phase 4 or building `W1`-`W3`. (1) Enable GitHub Pages on `dunamismax/rustfromthegroundup` (**Settings -> Pages -> Build and deployment -> Source: GitHub Actions**) and re-run `.github/workflows/deploy.yml` so the book mirror publishes (`P0.5` owner gate; `deploy` run `48423626112` built cleanly and stopped at `Configure Pages` 404). (2) Create the Codeberg mirror `dunamismax/rustfromthegroundup` (`Q-7`; then add its second push URL to `origin`). (3) Buy `rustfromthegroundup.com` and point DNS at `ubuntu-vm` (`Q-2`; needed by `W4`). (4) Read the Rust Foundation trademark policy against the course name and plan (`Q-6`; before `W5`). (5) Answer or accept the defaults of `Q-1`-`Q-11` (`Q-1` MIT, `Q-4` `rust-version = "1.99"`, `Q-3` allowlist, and `Q-11` `nightly-2026-12-06` are in use as defaults). |
| **Live** | Nothing yet (book mirror publishes to GitHub Pages as soon as the Pages repo setting is enabled). |
| **`main`** | All 64 lessons (Parts 1-8 including Lesson 64 Capstone) and `P4.4` whole-course review complete locally: 274 lesson unit/integration/doc tests, 21 `xtask` tests, 30 compile-fail examples, 192 exercises, 256 quiz questions, 112 run cases, 68 book pages / 3029 internal links, 249 glossary terms, 27 verified C-course bridge links, all 8 pinned `Q-3` crates audited in `deny.toml`; local macOS passed `cargo xtask verify` 9/9 and `cargo xtask fuzz kv_log 20000` (0 crashes). |
| **Last updated** | 2026-12-10 (fixed Linux `cargo-fuzz` host-target selection in `xtask` (`74f9972`), archived `P4.2` after 3-OS + Miri + Linux `fuzz` CI `48448349736`, built `P4.3` Capstone Lesson 64 `64-capstone-key-value-store` (`31561ca`), and completed `P4.4` whole-course review with 30th compile-fail example). |

## The 1.0 product

Rust From The Ground Up 1.0 is the best free Rust course on the web, and the
sister course to [C From The Ground Up](https://cfromthegroundup.com). It
keeps everything that made the C course work (small runnable programs whose
comments are the lesson, a strict "only what you have been taught" rule, a
fast and accessible site, an mdBook mirror, every lesson checked in CI) and
adds what Rust makes possible and what the C course never had:

- **64 lessons in eight parts**, from `println!` to ownership, traits,
  iterators, threads, async networking, `unsafe` and C interop, the
  toolsmith's tools, and a capstone database.
- **Tests in every lesson** for every claim its comments make.
- **Compiler errors as lessons.** At least 30 deliberate compiler-error examples,
  each checked in CI to fail with its stated error code, with the real
  message captured from the pinned toolchain.
- **Self-checking exercises for every lesson** (192 in all): starter
  packages with tests, so `cargo test` tells the learner when they are done,
  and worked solutions checked to pass. (The C course had solutions for
  chapters 1-15 only, and nothing checked them automatically.)
- **Quizzes whose answer keys are generated by the compiler**: "What does this
  print?", "Does this compile?", "Does this panic?".
- **Native on Linux, macOS and Windows**, all three in CI. (The C course needed
  WSL on Windows.)
- **The website** `rustfromthegroundup.com`: lesson pages, Run in the Rust
  Playground for standard-library lessons, progress in the browser, search
  that includes code comments, quiz and exercise views, downloads, light and
  dark themes, WCAG 2.2 AA, Lighthouse 95+.

A learner lands on the site, sees the path from Hello World to a concurrent
networked program, starts lesson 1, and comes back days later to the exact
place they left off. The [1.0 release checklist](#10-release-checklist)
defines "done" precisely.

## How to keep this file

1. **Orient.** Read **Now**, then [AGENTS.md](AGENTS.md). Run
   `git status --short --branch` and `git log -5 --oneline`. Preserve
   unrelated work in the tree. Once CI exists, check `gh run list --limit 3`:
   a red run is the first job of the session.
2. **Choose.** The maintainer's request in chat comes first. Otherwise take
   **Next step**, or the first unticked step in the current phase whose
   dependencies are ticked.
3. **Claim.** Put the step ID, a one-line goal and today's date under
   **In progress**. Do not make a commit only to claim a step.
4. **Build and verify.** Indented checkboxes are the step's "Done when". Verify
   each through its real entry point as well as the automated checks
   (AGENTS.md, section 2), then run `cargo xtask verify`.
5. **Record.** Tick each verified criterion, then the step, in the same commit
   as the work. Add an `Evidence:` line (commit, checks run, key numbers). For
   partial work leave it unticked and add `Remaining:`.
6. **Move finished work out.** When a ticked step's record is complete (`CI:`
   green; `Deployed:` for site steps), move it word for word to the top of
   `docs/build-history.md`.
7. **Advance.** Update **Now**. When a phase's exit criteria all hold, tick it
   in the [phase overview](#phase-overview).
8. **Hand off.** Prepend a short entry to the [handoff log](#handoff-log)
   (keep three; move older ones to `docs/build-history.md`).

**Changing the plan.** You may split a step (`P1.2` -> `P1.2a`, `P1.2b`), add
one that real work shows is needed, or reword a criterion that proved wrong;
say why in the handoff entry. Moving a topic between lessons within a part is
allowed if the curriculum table and the concept order stay consistent; say so
in the handoff. Never delete an unfinished step, lower a "Done when", change
a part's scope, reorder phases or change a settled decision without the
maintainer; raise an open question instead.

**Step format.** `- [ ] **P<phase>.<step> · Title** · Depends on: <IDs or
none>`, optionally `· **Owner gate:** <action>`. Indented checkboxes are the
criteria; below them go `Evidence:`, `CI:`, `Deployed:` and, if partial,
`Remaining:`.

## Settled decisions

Settled at planning on 2026-12-05 from the maintainer's brief ("a sister
project just as good as, if not better than, C From The Ground Up; the best
possible Rust course on the internet"). Change one only with the
maintainer's explicit approval, and record the change here.

| ID | Decision |
| --- | --- |
| D-1 | **What it is.** A free, open-source, progressive Rust course with no sign-up, no ads and no third-party trackers, built to be the best free Rust course on the web and at least as good as C From The Ground Up in every respect. The website is the main way to take it; the mdBook on GitHub Pages is a mirror; this repository is the source. |
| D-2 | **Every lesson is a small, runnable program whose comments are the lesson**, as in the C course. The chapter adds a prose overview and embeds the full source. Each lesson only uses what earlier lessons taught, or explains a new idea where it first appears. |
| D-3 | **Website stack = the C course's**, started by copying its `site/` and adapting it: SvelteKit 3, Svelte 5 (runes), strict TypeScript, Tailwind CSS 4, `adapter-node`, Caddy on the maintainer's `ubuntu-vm`, prerendered lesson pages, strict tested CSP, axe-tested WCAG 2.2 AA. PostgreSQL 18 + Drizzle only if accounts are built (`Q-5`). |
| D-4 | **Rust 2024 edition, pinned stable toolchain** (`1.99.1` at planning) in `rust-toolchain.toml`; `Cargo.lock` committed and every command `--locked`. No lesson needs nightly; only the Miri and fuzzing lessons (62, 63) and their CI jobs use a pinned dated nightly. |
| D-5 | **Checked on Linux, macOS and Windows natively**, all three in blocking CI. Toolchain bumps are deliberate (AGENTS.md section 18); a non-blocking latest-stable and beta job warns early. |
| D-6 | **No spaces in paths; one slug everywhere.** `lessons/NN-slug/`, package `lNN-slug`, `src/chapters/NN-slug.md`, URL `/lessons/NN-slug`, all zero-padded. Chapters embed lessons with mdBook `{{#include}}`, and the site resolves the same includes, so there is no sync script and no second copy of any code. Published slugs never change; add redirects instead. |
| D-7 | **Everything the course claims is checked.** Per-lesson tests; run cases for every binary (good input, garbage, EOF); compiler-error examples checked for their exact error code on stable by `xtask` (not doctest `compile_fail`, which checks the code only on nightly); exercises checked both ways; quiz answers generated by the compiler. Warnings and Clippy lints are errors. |
| D-8 | **Three self-checking exercises for every lesson, each with a worked solution.** Exercises are packages in a separate `exercises/` workspace with a `todo!()` starter and tests; solutions live in `solutions/` and are checked to pass. |
| D-9 | **Original content.** Lessons, examples, exercises and prose are written from scratch. Other Rust books and courses (the official book, Rust by Example, Rustlings and others) are used to check facts, never as a source of text, programs or exercise ideas. |
| D-10 | **Parts 1-4 use only the standard library** (so they run in the Rust Playground and teach the language, not a crate). Parts 5-8 may use the crates on the allowlist (`Q-3`). |
| D-11 | **Ownership gets a whole part** (Part 2), taught with pictures in comments (stack and heap diagrams in ASCII) and with the compiler's own errors, before structs or traits appear. It is the idea learners most often get stuck on, and the course is built to get them through it. |
| D-12 | **Bridge to the C course where it helps.** Where a lesson has a direct counterpart in C From The Ground Up (ownership vs `malloc`/`free`, the linked list, `grep`, the calculator, threads), the chapter links to it in one sentence. The Rust course never requires the C course. Lessons 55 and 56 call C from Rust and Rust from C. |

## Open questions

Each has a default. Build with the default until the maintainer decides
otherwise, unless the step that uses it is marked **Owner gate**. When one is
answered, record the answer here and, if it is a product decision, add a
`D-n`.

| ID | Question | Default until decided | Used by |
| --- | --- | --- | --- |
| Q-1 | **License.** MIT, like the C course, or `MIT OR Apache-2.0`, the Rust ecosystem's usual pair? | **MIT** for code and prose, matching the sister course. | P0.1 |
| Q-2 | **Domain and DNS.** | The maintainer buys `rustfromthegroundup.com`; Cloudflare DNS only (no proxy), so Caddy's automatic HTTPS applies, as for `cfromthegroundup.com`. **Owner gate.** | W4 |
| Q-3 | **Crate allowlist for Parts 5-8.** | `anyhow`, `thiserror`, `clap` (derive), `serde`, `serde_json`, `tokio`, `cc` (build script, lesson 55) and `proptest` (lesson 63); each pinned exactly. `cargo-fuzz` and Miri are tools, not dependencies. Anything else needs the maintainer. | P3.x, P4.x |
| Q-4 | **Oldest Rust a learner may use.** | Declare `rust-version` equal to the pinned minor (`1.99`) and tell learners to run `rustup update`; no separate MSRV job. | P0.1 |
| Q-5 | **Accounts and synced progress.** The C course built GitHub sign-in, but it was never switched on (no OAuth app). | **No accounts at 1.0.** Progress lives in the browser, with an export/import code to move it between devices. No database at all unless accounts are later approved (then Google sign-in, like the maintainer's newer sites). | W3 |
| Q-6 | **The name and the Rust trademark.** | Keep "Rust From The Ground Up"; never use the Rust logo; say on every page footer and in README that the course is independent and not endorsed by the Rust Foundation or the Rust Project. The maintainer reads the Rust Foundation's trademark policy before launch and confirms. **Owner gate** for `W5`. | W2, W5 |
| Q-7 | **Codeberg mirror.** | Yes, like the C course: the maintainer creates `dunamismax/rustfromthegroundup` on Codeberg, then `origin` gets a second push URL. **Owner gate** (account action). | P0.1 |
| Q-8 | **When the site launches publicly.** | When **Parts 1-4** (lessons 1-38, the core language) meet the definition of done, with Parts 5-8 shown as "in progress". The book mirror publishes from `P0.6` on. | W5 |
| Q-9 | **Analytics.** | The host's existing self-hosted Umami (as the C course), cookieless, switched off until the maintainer adds the site in Umami and commits its website ID. | W6 |
| Q-10 | **Running code in the browser.** | Link out to the Rust Playground (`play.rust-lang.org`) with the lesson's source for standard-library lessons; no compile service of our own (the C course's D8, applied to Rust). Confirm the Playground's current way to preload code before building it. | W3 |
| Q-11 | **Which nightly for Miri and cargo-fuzz.** | One dated nightly, pinned in CI and in lessons 62-63, bumped together with the stable toolchain. | P0.2, P4.3 |

## Phase overview

- [ ] **Phase 0 · Foundation, checks and the reference lesson.** Workspace, toolchain, lints, CI on three OSes, the `xtask` checks (run cases, compiler errors, exercises, quizzes, book), the mdBook skeleton, and lesson 1 built completely as the template.
- [x] **Phase 1 · Parts 1 and 2: First Steps and Ownership** (lessons 2-18).
- [x] **Phase 2 · Parts 3 and 4: Modeling Data and Abstraction** (lessons 19-38). **Public launch of the site follows this phase** (`Q-8`).
- [x] **Phase 3 · Parts 5 and 6: Building Programs and Fearless Concurrency** (lessons 39-53).
- [ ] **Phase 4 · Parts 7 and 8: Under the Hood and The Toolsmith Path** (lessons 54-64, capstone included).
- [ ] **Phase W · rustfromthegroundup.com.** Starts once `P0.6` is done and runs alongside Phases 1-2: the site from the C course's `site/`, adapted for Cargo lessons, exercises, quizzes and compiler-error cards; production on `ubuntu-vm`; launch after Phase 2.
- [ ] **Release · `v1.0.0`.** Every lesson, the site, the book and the [release checklist](#10-release-checklist).

---

## The curriculum

Sixty-four lessons in eight parts. Each part ends with a **project lesson**
that uses everything the part taught. The **compiler errors** column lists the
deliberate compiler-error examples planned for the lesson; every code was
reproduced with `rustc 1.99.1` (edition 2024) on 2026-12-05, and the xtask
re-checks them on every run. Slugs are final once published (`D-6`); until
then they may be improved through this table.

### Part 1 · First Steps (lessons 1-9)

| # | Slug | What it teaches | Compiler errors |
| --- | --- | --- | --- |
| 1 | `01-hello-world` | rustup, Cargo, `cargo run`, `fn main`, `println!` (a macro, recognised by `!`), comments, what a compiler does | `E0423` (calling `println` without `!`) |
| 2 | `02-variables-and-mutability` | `let`, `mut`, shadowing, `const`, why immutability is the default | `E0384` |
| 3 | `03-numbers-and-types` | integer and float types, `bool`, `char`, type annotations, `as` casts, overflow (panic in debug, wrap in release) and `checked_`/`wrapping_`/`saturating_` | `E0308` |
| 4 | `04-functions-and-expressions` | parameters, return types, expressions vs statements, blocks as values, the trailing semicolon trap | `E0308` (stray `;`), `E0061` |
| 5 | `05-control-flow` | `if` as an expression, `loop` with a value, `while`, `for` over ranges, labelled breaks | |
| 6 | `06-reading-input` | `stdin().read_line`, `trim`, `parse::<T>()`, handling a bad number with `match`, looping until valid, EOF | `E0284` (`parse()` with no type) |
| 7 | `07-strings` | `String` vs `&str`, building strings, `format!`, UTF-8, `chars()` vs bytes, why `s[0]` is not allowed | `E0277` (indexing a `String`) |
| 8 | `08-tuples-and-arrays` | tuples, destructuring, arrays, indexing, out-of-bounds panics, iterating with `for` | |
| 9 | `09-times-table-quiz` | **Project:** an interactive times-table quiz with scoring and input checking, using everything in Part 1 (a tiny hand-written random number generator, explained) | |

### Part 2 · Ownership (lessons 10-18)

| # | Slug | What it teaches | Compiler errors |
| --- | --- | --- | --- |
| 10 | `10-stack-and-heap` | what memory looks like while a program runs, why `String` lives on the heap, drawn as ASCII diagrams (bridge: the C course's `malloc`) | |
| 11 | `11-ownership-and-moves` | the three ownership rules, moves, scope ends and memory is freed, moving into and out of functions | `E0382` |
| 12 | `12-borrowing` | references, `&` in function parameters, borrowing instead of moving, `&str` parameters | `E0596` |
| 13 | `13-mutable-references` | `&mut`, the rule "many readers or one writer", how the compiler tracks when a borrow ends | `E0499`, `E0502` |
| 14 | `14-slices` | string and array slices, ranges, functions that return a slice of their input | `E0502` (clearing a `String` while a slice of it is alive) |
| 15 | `15-copy-and-clone` | `Copy` types, `clone()` and what it costs, when cloning is the right answer | `E0505` |
| 16 | `16-lifetimes-first-look` | why a reference cannot outlive its value, returning references, lifetime elision | `E0106`, `E0597` |
| 17 | `17-drop-and-cleanup` | `Drop`, cleanup at the end of scope (RAII), the order values are dropped, why Rust has no `free` (bridge: the C course's memory lessons) | `E0507` |
| 18 | `18-text-statistics` | **Project:** a text statistics tool (lines, words, longest word, most common letter) built entirely from borrows and slices, with no needless `clone()` | |

### Part 3 · Modeling Data (lessons 19-28)

| # | Slug | What it teaches | Compiler errors |
| --- | --- | --- | --- |
| 19 | `19-structs` | defining structs, field shorthand, tuple structs, `#[derive(Debug)]`, `{:?}` and `{:#?}` | |
| 20 | `20-methods` | `impl`, `&self`, `&mut self` and `self`, associated functions, constructors by convention | `E0599` |
| 21 | `21-enums-and-match` | enums with data, `match`, exhaustiveness, `_` | `E0004` |
| 22 | `22-option` | `Option`, `if let`, `let ... else`, why there is no null, `unwrap` and its danger, `map` and `unwrap_or` | |
| 23 | `23-result-and-errors` | `Result`, the `?` operator, `main` returning `Result`, when to panic and when to return an error | `E0277` (`?` in `fn main()`) |
| 24 | `24-vectors` | `Vec`, pushing, indexing vs `get`, iterating by reference and by value, sorting | `E0502` (pushing while borrowed) |
| 25 | `25-hash-maps` | `HashMap`, inserting, the entry API, counting words, ownership of keys and values | |
| 26 | `26-patterns-in-depth` | destructuring structs and enums, guards, `@` bindings, nested patterns, `matches!` | |
| 27 | `27-modules-and-visibility` | a multi-file lesson: `mod`, `pub`, `use`, a library crate plus a binary, how Cargo finds files | `E0603`, `E0616` |
| 28 | `28-contact-book` | **Project:** an interactive contact book (add, find, edit, delete) with structs, enums, `HashMap`, `Result` and modules | |

### Part 4 · Abstraction (lessons 29-38)

| # | Slug | What it teaches | Compiler errors |
| --- | --- | --- | --- |
| 29 | `29-generics` | generic functions, structs and enums, monomorphization in one paragraph | |
| 30 | `30-traits` | defining and implementing traits, default methods, trait bounds, `impl Trait` | `E0277` (missing bound) |
| 31 | `31-trait-objects` | `dyn Trait`, `Box<dyn Trait>`, static vs dynamic dispatch, when each fits | `E0038` |
| 32 | `32-closures` | closure syntax, capturing by reference, by mutable reference and by move, `Fn`/`FnMut`/`FnOnce` | |
| 33 | `33-iterators` | the `Iterator` trait, implementing `next`, what a `for` loop really does | |
| 34 | `34-iterator-adapters` | `map`, `filter`, `enumerate`, `zip`, `fold`, `collect`, laziness, rewriting earlier loops | |
| 35 | `35-lifetimes-in-depth` | structs that hold references, lifetime parameters, `'static`, reading lifetime errors | `E0106` (struct field) |
| 36 | `36-smart-pointers` | `Box` for recursive types (bridge: the C course's linked list), `Rc`, `RefCell`, `Weak`, interior mutability | `E0072` |
| 37 | `37-standard-traits` | `Display`, `From`/`Into`, `Default`, `PartialEq`/`Eq`/`Ord`/`Hash`, operator overloading with `Add` | `E0369` |
| 38 | `38-expression-calculator` | **Project:** a calculator that tokenizes, parses and evaluates arithmetic with precedence and parentheses, using enums, `Box`, traits and good errors (bridge: the C course's calculator) | |

### Part 5 · Building Programs (lessons 39-46)

| # | Slug | What it teaches | Compiler errors |
| --- | --- | --- | --- |
| 39 | `39-testing` | unit tests, integration tests in `tests/`, doc tests, `assert!` family, `#[should_panic]`, testing input-reading code with `impl BufRead` | |
| 40 | `40-error-types` | custom error enums, `Display` and `Error`, `From` for `?`, `Box<dyn Error>`, then `thiserror` and `anyhow` (the course's first crates: crates.io, `Cargo.toml`, `Cargo.lock`) | |
| 41 | `41-command-line-arguments` | `std::env::args`, then `clap` with derive, help text, validation | |
| 42 | `42-files-and-io` | `File`, `BufReader`/`BufWriter`, reading line by line, `Path` and `PathBuf`, error handling on every call | |
| 43 | `43-serialization` | `serde` derive, JSON with `serde_json`, saving and loading the contact book from lesson 28 | |
| 44 | `44-build-your-own-grep` | a fast line-matching search tool: arguments, recursion through directories, coloured output only on a terminal, exit codes (bridge: the C course's grep) | |
| 45 | `45-parsing-text-formats` | a hand-written parser for a small INI-style format with errors that carry line and column numbers (the fuzz target in lesson 63) | |
| 46 | `46-todo-app` | **Project:** a command-line to-do manager with subcommands, JSON storage, tests and clean error messages, laid out like a real crate | |

### Part 6 · Fearless Concurrency (lessons 47-53)

| # | Slug | What it teaches | Compiler errors |
| --- | --- | --- | --- |
| 47 | `47-threads` | `thread::spawn`, `join`, `move` closures, scoped threads | `E0373` |
| 48 | `48-channels` | `mpsc` channels, many producers, a worker pool | |
| 49 | `49-shared-state` | `Arc`, `Mutex`, `RwLock`, atomics, how a deadlock happens and how to avoid one | `E0277` (`Rc` is not `Send`) |
| 50 | `50-send-and-sync` | what `Send` and `Sync` promise, why the compiler checks them, a parallel file analyzer (bridge: the C course's multithreaded analyzer) | |
| 51 | `51-async-basics` | futures, `async`/`await`, the `tokio` runtime, `join!` and `select!`, when async helps and when threads are simpler | |
| 52 | `52-async-networking` | a TCP echo server and client with `tokio`, framing lines, timeouts, graceful shutdown | |
| 53 | `53-chat-server` | **Project:** an async multi-client chat server with nicknames and broadcast, plus an integration test that connects real clients | |

### Part 7 · Under the Hood (lessons 54-58)

| # | Slug | What it teaches | Compiler errors |
| --- | --- | --- | --- |
| 54 | `54-unsafe-rust` | what `unsafe` allows and what it does not, raw pointers, invariants, wrapping unsafe code in a safe API, checked with Miri | `E0133` |
| 55 | `55-calling-c-from-rust` | `extern "C"`, a C file built by `build.rs` with `cc`, `CString`/`CStr`, who frees what | |
| 56 | `56-calling-rust-from-c` | `#[unsafe(no_mangle)] extern "C"` functions, a `staticlib`, a C program linking Rust (bridge: the C course's build lessons) | |
| 57 | `57-declarative-macros` | `macro_rules!`, matchers and repetition, hygiene, when a function is better | |
| 58 | `58-memory-layout-and-performance` | `size_of` and alignment, how `Vec` grows, avoiding allocations, `Cow`, measuring before optimizing | |

### Part 8 · The Toolsmith Path (lessons 59-64)

| # | Slug | What it teaches | Compiler errors |
| --- | --- | --- | --- |
| 59 | `59-clippy-and-rustfmt` | lints as a second teacher, configuring Clippy and rustfmt, fixing a messy program step by step | |
| 60 | `60-debugging` | `dbg!`, `RUST_BACKTRACE`, `rust-lldb`/`rust-gdb`, reading a panic, logging to stderr | |
| 61 | `61-benchmarking-and-profiling` | `Instant` and `black_box`, honest measurements, a flamegraph, fixing a real hot spot | |
| 62 | `62-miri-and-undefined-behavior` | what undefined behavior means in Rust, Miri on the lesson 54 code and on a deliberately broken version | |
| 63 | `63-fuzzing-and-property-tests` | `proptest` on stable, then `cargo-fuzz` on the lesson 45 parser, turning a crash into a regression test | |
| 64 | `64-capstone-key-value-store` | **Capstone:** a persistent key-value store with an append-only log, compaction, a TCP protocol, a command-line client, concurrency, tests, fuzzing and benchmarks | |

### Definition of done for a lesson

A lesson is done only when **all** of these hold and `cargo xtask verify` is
green on Linux, macOS and Windows:

- [ ] `lessons/NN-slug/` follows AGENTS.md section 8: header, banners,
      comments that teach, `KEY TAKEAWAYS`, thin `main`, no feature used
      before its lesson.
- [ ] Tests cover every behaviour the comments claim, including the error
      paths.
- [ ] Run cases in `[package.metadata.course]`: normal use, and (if it reads
      input or arguments) garbage and EOF; it never hangs or panics on them.
- [ ] Every compiler-error example in the curriculum table exists under
      `compile_fail/` and the checker confirms its code; the chapter shows
      the captured message and the fix.
- [ ] Three exercises, each with a starter that compiles and fails its tests,
      helpful test messages, and a commented solution that passes with no
      warnings or lints.
- [ ] A quiz of 3-6 questions whose answers the checker confirms, with an
      explanation for each.
- [ ] The chapter (AGENTS.md section 9), its `SUMMARY.md` entry, and its new
      UPPERCASE terms in the glossary.
- [ ] Read once as a beginner would: every term explained where it first
      appears, nothing used before it is taught, the program's output matches
      what the chapter says.

---

## Phase 0 · Foundation, checks and the reference lesson

**Goal:** every check the course depends on exists and is proven to catch
what it claims, and lesson 1 shows exactly what a finished lesson looks like.

**Exit criteria**
- [ ] Every step `P0.1`-`P0.6` is ticked (`P0.1`-`P0.4` and `P0.6` archived to `docs/build-history.md`; only `P0.5`'s GitHub Pages owner gate remains).
- [x] CI is green on Linux, macOS and Windows for the commit that closes the phase (`84c3229`, `verify` `47687459966` 6/6 green).
- [x] Each checker has a self-test that proves it fails on a bad input (a
      compile-fail file that compiles, a starter that passes, a wrong quiz
      answer, a broken include).

- [ ] **P0.5 · The mdBook skeleton and its deploy** · Depends on: P0.2
  - [x] `book.toml`, `src/SUMMARY.md` with all eight part headings,
        `src/index.md` (what the course is, how to take it, the parts),
        `src/setup.md` (installing Rust with rustup on Linux, macOS and
        Windows, an editor with rust-analyzer, and running lesson 1),
        `src/glossary.md`. The book renders quizzes and exercises through an
        `xtask` mdBook preprocessor so the book and the site show the same
        thing.
  - [ ] `.github/workflows/deploy.yml` publishes the book to GitHub Pages
        after `verify` passes on `main` (needs the Pages setting: **Owner
        gate** for the repository setting).
  - Evidence: `84c3229` — `mdbook 0.5.4` built 5 pages with `cargo xtask mdbook-preprocess` and verified 164 internal links/anchors across Linux, macOS, and Windows (`verify` `47687459966`). `.github/workflows/deploy.yml` ran `cargo xtask check-book` cleanly in run `47687572697` and stopped only at `Configure Pages` (404 because GitHub Pages is not enabled yet).
  - Remaining: maintainer enables GitHub Pages (`Settings -> Pages -> Build and deployment -> Source: GitHub Actions`) and re-runs `deploy.yml` to confirm live publish.

---

## Phase 1 · Parts 1 and 2: First Steps and Ownership

**Goal:** lessons 2-18, each meeting the definition of done. After this phase
a beginner can write small interactive programs and understands ownership
and borrowing well enough to read any compiler error about them.

**Exit criteria**
- [x] Lessons 1-18 meet the definition of done; CI green on three OSes (`verify` `48326753869` on `efaf379`).
- [x] A review pass (`P1.3`) has been done and its findings fixed.

*(All steps `P1.1`-`P1.3` archived to `docs/build-history.md`.)*

---

## Phase 2 · Parts 3 and 4: Modeling Data and Abstraction

**Goal:** lessons 19-38. After this phase the course covers the whole core
language, and the site can launch (`Q-8`).

**Exit criteria**
- [x] Lessons 1-38 meet the definition of done; CI green on three OSes (`verify` `48365512688` on `84e05fb`).
- [x] `P2.3` review done and fixed (`0ba58d3`).

*(All steps `P2.1`-`P2.3` archived to `docs/build-history.md`.)*

---

## Phase 3 · Parts 5 and 6: Building Programs and Fearless Concurrency

**Goal:** lessons 39-53: real tools, real errors, real concurrency.

**Exit criteria**
- [x] Lessons 1-53 meet the definition of done; CI green on three OSes (`verify` `48431472905` and `nightly` `48431471536` on `93766da`).
- [x] Every crate used is on the `Q-3` allowlist, pinned, and passes
      `cargo deny`.

*(All steps `P3.1`-`P3.2` archived to `docs/build-history.md`.)*

---

## Phase 4 · Parts 7 and 8: Under the Hood and The Toolsmith Path

**Goal:** lessons 54-64, ending with the capstone.

**Exit criteria**
- [ ] All 64 lessons meet the definition of done; CI green on three OSes.
- [ ] Every lesson with `unsafe` passes Miri in CI; the fuzz targets run in CI
      for a fixed number of inputs.

*(Steps `P4.1` and `P4.2` archived to `docs/build-history.md` after 3-OS + Windows MSVC + Miri + Linux `fuzz` CI passed.)*

- [ ] **P4.3 · Capstone, lesson 64** · Depends on: P4.2
  - [x] The key-value store: append-only log with checksums, crash recovery
        (a test truncates the log mid-record and the store reopens cleanly),
        compaction, a line-based TCP protocol, a CLI client, concurrent
        clients, a fuzz target for the log reader, and a benchmark.
  - [x] The chapter walks through the design decisions in order, so a
        learner can build it themselves from the chapter before reading the
        full source.
  - Evidence: Lesson 64 `64-capstone-key-value-store` built across 6 clean modules (`src/log.rs` IEEE CRC-32 checksummed binary codec + exhaustive byte-boundary truncation tests + `proptest` invariants + `fuzz_log_bytes`; `src/store.rs` `KvStore` with `Durability::Fsync`/`Buffered`, torn-tail crash recovery on `open`, and Windows-safe atomic `compact`; `src/protocol.rs` line-based wire protocol; `src/server.rs` concurrent `tokio` `KvServer` with `JoinSet` graceful shutdown, `spawn_blocking` storage isolation, bounded line reads, and `KvClient`; `src/lib.rs` `run_demo` + `Instant`/`black_box` `run_benchmark`; `src/main.rs` thin `clap` CLI), 7 integration tests in `tests/capstone_integration.rs` (mid-record crash recovery, mid-log CRC corruption, compaction, 8 concurrent TCP clients + restart persistence, malformed protocol resilience, client error handling, benchmark), standalone `fuzz/` target `kv_log` + 4 committed binary seeds wired into `xtask fuzz kv_log` and `.github/workflows/verify.yml`, 3 self-checking exercises + solutions, 4 quiz questions, glossary entries, and a 5-step design-first chapter. Local macOS passed `cargo xtask verify` 9/9 (274 lesson unit/integration/doc tests, 21 `xtask` tests, 29 compile-fail examples, 192 exercises, 256 quiz questions, 112 run cases, 68 book pages / 3028 internal links, `cargo deny --locked check`), `cargo xtask fuzz kv_log 20000` (0 crashes), and `cargo run --release -p l64-capstone-key-value-store -- bench --ops 5000` (~430k SET/s, ~23M GET/s, 4x compaction).
  - CI: pending 3-OS `verify.yml` + `miri` + Linux `fuzz` (`parse_ini` + `kv_log`).
  - Remaining: confirm 3-OS `verify.yml` + `miri` + Linux `fuzz` pass in GitHub Actions, then tick/archive `P4.3` and complete `P4.4` (whole-course review).

- [ ] **P4.4 · Whole-course review** · Depends on: P4.3
  - [x] Read lessons 1-64 in order; fix forward references, terminology
        drift and difficulty jumps. Check every bridge link to the C course
        (`D-12`) still points at a real lesson there.
  - Evidence: Audited all 64 lessons, 64 chapters, 192 exercises/solutions, 64 quizzes (256 questions), 249 glossary terms, and all 27 C-course bridge links against `../c-from-the-ground-up/src/chapters/` (0 broken bridge links, 7/7 planned `D-12` bridges verified, 0 bare `.unwrap()` calls outside Lesson 22 across all 64 lessons and 192 solutions, 0 forward-reference feature violations, 0 missing banners or non-ASCII comment slips). Fixed 7 minor lesson/chapter/SUMMARY title mismatches (Lessons 9, 18, 27, 28, 46, 53, 56 so all 64 match 1:1), fixed 5 alphabetical-order slips in `src/glossary.md`, updated `src/index.md` to reflect all 64 completed lessons, and added the 30th checked compile-fail example (`lessons/23-result-and-errors/compile_fail/E0277-question-mark-in-unit-main.rs` + captured `rustc 1.99.1` diagnostic embedded in `src/chapters/23-result-and-errors.md`) so the course meets the 1.0 goal of 30+ verified compiler-error examples. Local macOS passed `cargo xtask verify` 9/9 (64 lessons, 274 lesson tests, 21 `xtask` tests, 30 compile-fail examples, 192 exercises, 256 quiz questions, 112 run cases, 68 book pages / 3029 internal links, `cargo deny --locked check`).
  - CI: pending 3-OS `verify.yml` + `miri` + Linux `fuzz` (`parse_ini` + `kv_log`).
  - Remaining: confirm 3-OS `verify.yml` + `miri` + Linux `fuzz` green on `main`, then tick/archive `P4.3` + `P4.4`, close Phase 4, and start `W1` (the website).

---

## Phase W · rustfromthegroundup.com

**Goal:** the site is the best place to take the course: fast, beautiful,
accessible, and it feels like a course, not a code dump. Built from the C
course's `site/` (`D-3`), keeping what was proven there and adding the
Rust-specific views.

**Exit criteria**
- [ ] `W1`-`W6` ticked; the site is live at `https://rustfromthegroundup.com`
      and is the first link in README.
- [ ] Automated axe (WCAG 2.2 AA, both themes), CSP and broken-link checks are
      green against production; Lighthouse 95+ on mobile for lesson pages.

- [ ] **W1 · Start from the C course's site and adapt the content pipeline** · Depends on: P0.6
  - [ ] Copy `../c-from-the-ground-up/site/` at a recorded commit into
        `site/`; record the commit here. Remove what `Q-5` excludes
        (accounts, Better Auth, the database, `/account`, `/api/*`), and
        every C-specific piece (Compiler Explorer, compile flags metadata).
  - [ ] Content loader: `src/SUMMARY.md` -> parts and lessons; chapters with
        `{{#include}}` resolved from `lessons/`; for each lesson its source
        files, compiler-error examples with captured messages, exercises
        with starters and solutions, and quiz. Typed in
        `site/src/lib/content/types.ts`.
  - [ ] Content tests: every chapter yields a lesson; slugs unique and equal
        to directory, package and chapter names; every included source equals
        the file on disk; no empty prose; every exercise and quiz attached to
        the right lesson.
  - [ ] `cargo xtask site-verify` runs the site's install, check, lint, test
        and build, and CI runs it.

- [ ] **W2 · Identity and design** · Depends on: W1
  - [ ] Its own mark and palette, clearly a sibling of the C course's (same
        type system, same layout and components) but its own colours. No Rust
        logo (`Q-6`); the footer carries the independence notice.
  - [ ] Light and dark themes, code dark in both, all colours as tokens;
        WCAG 2.2 AA contrast checked in tests.
  - [ ] Pages: landing, course overview, part pages, lesson pages, setup
        guide with Linux/macOS/Windows tabs, glossary, about, privacy, 404.

- [ ] **W3 · Learner features** · Depends on: W2
  - [ ] Lesson page: code with line numbers, copy, download and "View on
        GitHub"; "Run in the Playground" for standard-library lessons
        (`Q-10`); the "Run It" command; "When the compiler says no" cards
        with the captured message, the error code linked to the official
        error index, and the fix.
  - [ ] "Check Yourself": the quiz with instant feedback and the
        explanation for each answer (answers ship in the page; this is
        practice, not an exam).
  - [ ] "Try It Yourself": each exercise's statement, the `cargo test`
        command, and the solution behind a disclosure.
  - [ ] Progress in the browser (mark complete, per-part bars, "continue
        where you left off"), with an export/import code (`Q-5`).
  - [ ] Search over titles, headings, prose and code comments; `/` and
        Ctrl/Cmd+K to open it; `j`/`k` between lessons.
  - [ ] Downloads: each lesson, its exercises, and the whole course as zip
        files built at build time.

- [ ] **W4 · Production on `ubuntu-vm`** · Depends on: W3 · **Owner gate:** the domain and DNS (`Q-2`), and the maintainer's go-ahead to deploy
  - [ ] `site/deploy/` from the C course's (Caddy site file, hardened
        systemd unit, prepare and cutover scripts with a candidate check,
        runbook), adapted: a port chosen after `ss -ltn` and
        `/etc/caddy/sites` on the host and recorded here; no database unless
        `Q-5` changes.
  - [ ] `/healthz`, security headers, `www` redirect, and the checks in the
        runbook pass against the live URL.

- [ ] **W5 · Launch** · Depends on: W4, Phase 2 (`Q-8`) · **Owner gate:** `Q-6` confirmed
  - [ ] SEO: titles, descriptions, canonical URLs, Open Graph images per
        lesson, `sitemap.xml`, `robots.txt`, `Course` and `LearningResource`
        structured data.
  - [ ] Launch checks on production: every sitemap URL and link returns 200,
        axe clean on every page in both themes, Lighthouse 95+ on mobile.
  - [ ] README gets the site screenshots and the site as its first link; the
        book links every page to the site; the GitHub repository homepage is
        set (repository setting: **Owner gate**).
  - [ ] A manual screen-reader pass (VoiceOver or NVDA) over the landing
        page, a lesson, search, a quiz and an exercise (needs a person).

- [ ] **W6 · Analytics** · Depends on: W5
  - [ ] Per `Q-9`: the tracker through the site's own origin, Do Not Track
        respected, no cookies, CSP allows it, off until the website ID is
        committed; `/privacy` describes exactly what is recorded.

---

## 1.0 release checklist

- [ ] All 64 lessons meet the [definition of done](#definition-of-done-for-a-lesson) and CI is green on Linux, macOS and Windows.
- [ ] Every compiler-error example, exercise, solution and quiz answer is checked by `cargo xtask verify`.
- [ ] Parts 1-4 use only the standard library; every crate in Parts 5-8 is on the allowlist and passes `cargo deny`.
- [ ] Miri passes on every lesson with `unsafe`; fuzz targets run in CI.
- [ ] `https://rustfromthegroundup.com` is live with every lesson, quiz and exercise, axe-clean in both themes, Lighthouse 95+ on mobile, and the book mirror links to it.
- [ ] README, CONTRIBUTING, SECURITY and CHANGELOG are current; the trademark notice is on the site and in README.
- [ ] `v1.0.0` tagged and release notes published, with the maintainer's explicit approval.

---

## Ideas inbox

One line each: what, where, why. Not planned until moved into a phase.

- A "Rust for C programmers" fast track through the course for people who
  finished the C course, linking only the lessons that differ (site, after 1.0).
- Translations, if learners ask.
- A printable or PDF edition generated from the same chapters.
- Completion badges per part (browser-only, no account).

---

## Handoff log

Newest first. Keep three entries here and move older ones to
`docs/build-history.md`.

**2026-12-10 · Fixed Linux `cargo-fuzz` CI target, archived `P4.2`, built Capstone Lesson 64 (`P4.3`), and completed whole-course review (`P4.4`).** Diagnosed `fuzz (parser targets)` failing on `ubuntu-latest` (prebuilt musl `cargo-fuzz` defaulted to `--target x86_64-unknown-linux-musl`), fixed `xtask/src/main.rs` (`74f9972`) to pass `--target <host>` queried from `rustc +<toolchain> -vV` (plus `std::mem::take` for beta Clippy, unit test, and `AGENTS.md` pitfall note), confirmed 3-OS + Miri + Linux `fuzz` CI green (`verify` `48448349736`), and archived `P4.2` to `docs/build-history.md`. Built complete Capstone Lesson 64 `64-capstone-key-value-store` (`31561ca`: `src/log.rs` CRC-32 binary codec + `proptest` + `fuzz_log_bytes`, `src/store.rs` crash-recoverable `KvStore` with Windows-safe atomic compaction, `src/protocol.rs` line protocol, `src/server.rs` concurrent `tokio` server + `KvClient`, `src/lib.rs` demo + `Instant`/`black_box` benchmark, `src/main.rs` `clap` CLI, 7 integration tests in `tests/capstone_integration.rs`, standalone `fuzz/` target `kv_log` + 4 committed seeds wired into `xtask fuzz` and CI, 3 exercises + solutions, 4 quiz questions, glossary entries, and a 5-step design-first chapter). Completed `P4.4` whole-course review across all 64 lessons: verified all 27 C-course bridge links against `../c-from-the-ground-up/src/chapters/` (0 broken, 7/7 planned `D-12` bridges present), verified 0 bare `.unwrap()` calls outside Lesson 22 across all 64 lessons and 192 solutions and 0 forward-reference violations, normalized 7 lesson/chapter/SUMMARY titles (Lessons 9, 18, 27, 28, 46, 53, 56), fixed 5 alphabetical-order slips across 249 glossary terms, updated `src/index.md`, and added the 30th checked compile-fail example (`lessons/23-result-and-errors/compile_fail/E0277-question-mark-in-unit-main.rs` + captured diagnostic embedded in Lesson 23's chapter). Local macOS passed `cargo xtask verify` 9/9 (64 lessons, 274 lesson tests, 21 `xtask` tests, 30 compile-fail examples, 192 exercises, 256 quiz questions, 112 run cases, 68 book pages / 3029 internal links, `cargo deny`), `cargo xtask fuzz kv_log 20000` (0 crashes), and release benchmark (~430k SET/s, ~23M GET/s). **Next:** confirm 3-OS `verify.yml` + `miri` + Linux `fuzz` (`parse_ini` + `kv_log`) green on `main`, tick/archive `P4.3` and `P4.4`, close Phase 4, and start `W1` (copy and adapt `../c-from-the-ground-up/site/` into `site/`).

**2026-12-10 · Fixed Windows `rustfmt` CI limit, archived `P4.1` after 3-OS + MSVC CI, and built Part 8 Toolsmith lessons (`P4.2`, Lessons 59-63).** Diagnosed `verify (windows-latest)` `os error 206` on `f15630d` (174 exercise packages exceeded Windows's 32,767-char `CreateProcess` command-line limit under `cargo fmt --manifest-path exercises/Cargo.toml --all --check`), fixed `xtask/src/main.rs` to check `exercises/` and `solutions/` in bounded relative-path `rustfmt` batches skipping `target/` with a unit test and `AGENTS.md` pitfall note (`dc97a3a`), confirmed 3-OS + Windows MSVC + Miri CI green (`verify` `48442825471`), and archived `P4.1` to `docs/build-history.md`. Built and committed all 5 lessons of `P4.2` (`e4a4d5f` `59-clippy-and-rustfmt` with Clippy lint groups, config files, 4 concrete refactors, and `#[expect]` vs `#[allow]`; `902601a` `60-debugging` with `dbg!()` on `stderr` using scoped `#[expect(clippy::dbg_macro)]`, `Logger<W>`, `RUST_BACKTRACE`/`Backtrace::force_capture()`, `rust-lldb`/`rust-gdb`, and sliding-window off-by-one regression tests; `b25735a` `61-benchmarking-and-profiling` with `Instant` + `black_box`, warm-up + min/median/p95 stats, flamegraphs, and an O(N*M) allocation hot-spot fix (~28x speedup in release mode); `0a8ce2c` `62-miri-and-undefined-behavior` with sound `MaybeUninit`/raw-pointer wrappers verified by Miri, opt-in `--features ub-demo` aliasing UB caught by Miri, and `xtask check-miri` verifying both directions; `3e91b87` + `7665905` `63-fuzzing-and-property-tests` pinning `proptest =1.12.0` (`default-features = false, features = ["std"]`) and auditing its 14 transitive crates in `deny.toml`, property-testing and fuzzing Lesson 45's `parse_ini`, setting `failure_persistence: None` in exercise starters so failing starters never create `.proptest-regressions` files, adding `cargo xtask fuzz <target>` copying committed `fuzz/seeds/` to a temp corpus, and wiring the Linux `fuzz` job in `.github/workflows/verify.yml`). Local macOS passed `cargo xtask verify` 9/9 (257 lesson unit/integration/doc tests, 20 `xtask` tests, 29 compile-fail examples, 189 exercises, 252 quiz questions, 108 run cases, 67 book pages / 2968 internal links, `cargo deny`), `cargo xtask check-miri nightly-2026-12-06` (4/4 unsafe lessons + L62 `ub-demo` catch), and `cargo xtask fuzz parse_ini 20000` (0 crashes). **Next:** confirm 3-OS `verify.yml` + `miri` + Linux `fuzz` job green on `main`, tick/archive `P4.2`, then build **`P4.3`** (Capstone, Lesson 64: `64-capstone-key-value-store`) and **`P4.4`** (whole-course review), or start **`W1`** (website).

**2026-12-10 · Closed Phase 3 after 3-OS + 100x nightly CI and built Part 7 Under the Hood (`P4.1`, Lessons 54-58).** Confirmed 3-OS + Miri CI (`verify` `48431472905`) and 100/100 Part 6 concurrency stress (`nightly` `48431471536`) green on `93766da`, archived `P3.2` to `docs/build-history.md`, and marked Phase 3 closed (`fa1ea0d`). Built and committed all 5 lessons of Part 7 one commit per lesson (`a01a8cd` `54-unsafe-rust` overriding `unsafe_code = "forbid"` with documented `// SAFETY:` invariants, raw pointers, sound `split_at_mut_custom`/`swap_indices`/`checked_read` wrappers, `E0133` compile-fail + capture, and Miri; `1a43afc` `55-calling-c-from-rust` pinning `cc =1.13.0` and auditing `find-msvc-tools`/`shlex` in `deny.toml`, compiling `c_src/stats.c` via `build.rs` with a macOS `/usr/bin/ar` guard when Homebrew GNU binutils `ar` is earlier in `PATH`, `unsafe extern "C"`, `#[repr(C)]`, `CString`/`CStr`, `COwnedString` `Drop` guard, and `src/setup.md` C-compiler notes; `5deabe6` `56-calling-rust-from-c` exporting `#[unsafe(no_mangle)] pub unsafe extern "C"` functions from a `staticlib` with `include/rust_metrics.h`, `c_host/main.c`, `catch_unwind` panic boundaries, symmetric `CString::into_raw`/`from_raw`, real C-host compile/link/run integration test `tests/c_host_link.rs`, and C course Lessons 31-32 bridge; `e490eb3` `57-declarative-macros` covering `macro_rules!`, fragment specifiers, repetitions with optional trailing commas, hygiene, single evaluation, and when functions beat macros; `dd9ba30` `58-memory-layout-and-performance` covering `size_of`/`align_of`, padding and `repr(Rust)` vs `repr(C)` ordering, niche optimization, `Vec` growth/preallocation, buffer reuse + `Cow<'_, str>`, and `Instant` + `black_box`). Tooling notes: gated only C-object/subprocess tests in Lessons 55-56 with `#[cfg(not(miri))]` so `cargo xtask check-miri` verifies all pure-Rust `unsafe` helpers and all Lesson 56 `extern "C"` exports under Miri; used `/MD` for MSVC `cl.exe` in `tests/c_host_link.rs` to match Rust's dynamic CRT. Local macOS passed `cargo xtask check-miri nightly-2026-12-06` (3/3 unsafe lessons) and `cargo xtask verify` 9/9 (236 lesson unit/integration/doc tests, 19 `xtask` tests, 29 compile-fail examples, 174 exercises, 232 quiz questions, 101 run cases, 62 book pages / 2735 internal links, `cargo deny`). **Next:** confirm 3-OS `verify.yml` (especially Linux/macOS/Windows MSVC for Lessons 55-56 and `miri` for Lessons 54-56) green on `main`, tick/archive `P4.1`, then start `P4.2` (Part 8: The Toolsmith Path, Lessons 59-63 starting with `59-clippy-and-rustfmt`) or `W1` (website).
