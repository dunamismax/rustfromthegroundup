# Rust From The Ground Up build history

Completed steps, closed phases, and older handoff entries moved word for word
out of `BUILD.md` once their `Evidence:`, `CI:`, and (where applicable)
`Deployed:` lines are complete.

Agents do not read this file during normal work; durable conventions belong in
`AGENTS.md`.

<!-- NEWEST ENTRIES BELOW THIS LINE -->

## 2026-12-11 (Website W1-W3 verified green in CI)

### Phase W steps completed (`W1`, `W2`, `W3`)

- [x] **W1 · Start from the C course's site and adapt the content pipeline** · Depends on: P0.6
  - [x] Copy `../c-from-the-ground-up/site/` at a recorded commit (`c035edfc16be2039759f592066a533f3e73ffbcc`) into
        `site/`; record the commit here. Remove what `Q-5` excludes
        (accounts, Better Auth, the database, `/account`, `/api/*`), and
        every C-specific piece (Compiler Explorer, compile flags metadata).
  - [x] Content loader: `src/SUMMARY.md` -> parts and lessons; chapters with
        `{{#include}}` resolved from `lessons/`; for each lesson its source
        files, compiler-error examples with captured messages, exercises
        with starters and solutions, and quiz. Typed in
        `site/src/lib/content/types.ts`.
  - [x] Content tests: every chapter yields a lesson; slugs unique and equal
        to directory, package and chapter names; every included source equals
        the file on disk; no empty prose; every exercise and quiz attached to
        the right lesson.
  - [x] `cargo xtask site-verify` runs the site's install, check, lint, test
        and build, and CI runs it.
  - Evidence: Copied from `../c-from-the-ground-up/site/` at `c035edfc16be2039759f592066a533f3e73ffbcc` (`c035edf`), stripped Better Auth / Drizzle / PostgreSQL / `/account` / `/api/*` / Compiler Explorer, added `smol-toml =1.9.1` (BSD-3-Clause) for `Cargo.toml` and `quizzes/*.toml`, and built typed Rust content pipeline (`site/src/lib/content/types.ts`, `site/src/lib/server/content/{summary,chapter,metadata,quizzes,exercises,comments,highlight,page,index}.ts`). Verified Vitest unit/content suite covering all 64 lessons, 8 parts, 30 compile-fail examples, 192 exercises, 256 quiz questions, and 249 glossary terms, wired `cargo xtask verify` 10/10 + `--skip-site` for the 3-OS Rust CI matrix, and added the blocking `site` job in `.github/workflows/verify.yml` plus `pnpm audit` in `.github/workflows/audit.yml`.
  - CI: green (`verify` `48455163744` on `6904447`: 3-OS Rust matrix + `miri` + `fuzz` + `site` verify/E2E/a11y/CSP all passed).

- [x] **W2 · Identity and design** · Depends on: W1
  - [x] Its own mark and palette, clearly a sibling of the C course's (same
        type system, same layout and components) but its own colours. No Rust
        logo (`Q-6`); the footer carries the independence notice.
  - [x] Light and dark themes, code dark in both, all colours as tokens;
        WCAG 2.2 AA contrast checked in tests.
  - [x] Pages: landing, course overview, part pages, lesson pages, setup
        guide with Linux/macOS/Windows tabs, glossary, about, privacy, 404.
  - Evidence: Original geometric `R`-on-two-ground-bars mark (`Logo.svelte`, `favicon.svg`, `og.ts`), forge terracotta (`#a63a12` / `#f08b5c`) + deep verdigris teal (`#165e63` / `#6fd3d8`) sibling palette in `site/src/app.css` with dark code blocks in both themes (`--c-code-danger: #ff9b8f` for high-contrast `rustc` error headers), independence trademark notice in `SiteFooter.svelte` and `/about`, native Linux/macOS/Windows tabs on `/setup`, and all routes prerendered cleanly. Passed Playwright E2E tests including axe-core WCAG 2.2 AA across all page types and interactive states in both light and dark themes, plus visual check against `node build` in light, dark, and 390px mobile viewports.
  - CI: green (`verify` `48455163744` on `6904447`: `site` job passed).

- [x] **W3 · Learner features** · Depends on: W2
  - [x] Lesson page: code with line numbers, copy, download and "View on
        GitHub"; "Run in the Playground" for standard-library lessons
        (`Q-10`); the "Run It" command; "When the compiler says no" cards
        with the captured message, the error code linked to the official
        error index, and the fix.
  - [x] "Check Yourself": the quiz with instant feedback and the
        explanation for each answer (answers ship in the page; this is
        practice, not an exam).
  - [x] "Try It Yourself": each exercise's statement, the `cargo test`
        command, and the solution behind a disclosure.
  - [x] Progress in the browser (mark complete, per-part bars, "continue
        where you left off"), with an export/import code (`Q-5`).
  - [x] Search over titles, headings, prose and code comments; `/` and
        Ctrl/Cmd+K to open it; `j`/`k` between lessons.
  - [x] Downloads: each lesson, its exercises, and the whole course as zip
        files built at build time.
  - Evidence: Confirmed live that `play.rust-lang.org` returns HTTP 414 for >8 KB `?code=` URLs while `POST https://play.rust-lang.org/meta/gist` returns HTTP 200 with `access-control-allow-origin: *`, so `RunInPlayground.svelte` + `rust-playground.ts` posts lesson source to `/meta/gist` and opens `version=stable&mode=debug&edition=2024&gist=<id>` (CSP `connect-src` updated and tested in `csp.e2e.ts`). Built `CompileErrorSection.svelte` (30 cards with error-index links & captured `rustc` output), `QuizSection.svelte` (256 instant-feedback questions with score & explanations), `ExerciseCard.svelte` (192 copyable `cargo test`/`cargo check` commands + starter & worked solution disclosures), `ProgressTransfer.svelte` (`RFTGU1:<base64url>` export/import merge verified in unit + E2E tests), MiniSearch over prose/glossary/setup/Rust comments, and prerendered per-lesson + full-course `.zip` archives.
  - CI: green (`verify` `48455163744` on `6904447`: `site` job passed).

### Archived handoff entry (2026-12-10)

**2026-12-10 · Fixed Windows `rustfmt` CI limit, archived `P4.1` after 3-OS + MSVC CI, and built Part 8 Toolsmith lessons (`P4.2`, Lessons 59-63).** Diagnosed `verify (windows-latest)` `os error 206` on `f15630d` (174 exercise packages exceeded Windows's 32,767-char `CreateProcess` command-line limit under `cargo fmt --manifest-path exercises/Cargo.toml --all --check`), fixed `xtask/src/main.rs` to check `exercises/` and `solutions/` in bounded relative-path `rustfmt` batches skipping `target/` with a unit test and `AGENTS.md` pitfall note (`dc97a3a`), confirmed 3-OS + Windows MSVC + Miri CI green (`verify` `48442825471`), and archived `P4.1` to `docs/build-history.md`. Built and committed all 5 lessons of `P4.2` (`e4a4d5f` `59-clippy-and-rustfmt` with Clippy lint groups, config files, 4 concrete refactors, and `#[expect]` vs `#[allow]`; `902601a` `60-debugging` with `dbg!()` on `stderr` using scoped `#[expect(clippy::dbg_macro)]`, `Logger<W>`, `RUST_BACKTRACE`/`Backtrace::force_capture()`, `rust-lldb`/`rust-gdb`, and sliding-window off-by-one regression tests; `b25735a` `61-benchmarking-and-profiling` with `Instant` + `black_box`, warm-up + min/median/p95 stats, flamegraphs, and an O(N*M) allocation hot-spot fix (~28x speedup in release mode); `0a8ce2c` `62-miri-and-undefined-behavior` with sound `MaybeUninit`/raw-pointer wrappers verified by Miri, opt-in `--features ub-demo` aliasing UB caught by Miri, and `xtask check-miri` verifying both directions; `3e91b87` + `7665905` `63-fuzzing-and-property-tests` pinning `proptest =1.12.0` (`default-features = false, features = ["std"]`) and auditing its 14 transitive crates in `deny.toml`, property-testing and fuzzing Lesson 45's `parse_ini`, setting `failure_persistence: None` in exercise starters so failing starters never create `.proptest-regressions` files, adding `cargo xtask fuzz <target>` copying committed `fuzz/seeds/` to a temp corpus, and wiring the Linux `fuzz` job in `.github/workflows/verify.yml`). Local macOS passed `cargo xtask verify` 9/9 (257 lesson unit/integration/doc tests, 20 `xtask` tests, 29 compile-fail examples, 189 exercises, 252 quiz questions, 108 run cases, 67 book pages / 2968 internal links, `cargo deny`), `cargo xtask check-miri nightly-2026-12-06` (4/4 unsafe lessons + L62 `ub-demo` catch), and `cargo xtask fuzz parse_ini 20000` (0 crashes). **Next:** confirm 3-OS `verify.yml` + `miri` + Linux `fuzz` job green on `main`, tick/archive `P4.2`, then build **`P4.3`** (Capstone, Lesson 64: `64-capstone-key-value-store`) and **`P4.4`** (whole-course review), or start **`W1`** (website).

## 2026-12-10 (Phase 4 closed: all 64 lessons verified on 3-OS CI + Miri + Linux fuzz)

### Phase 4 steps completed (`P4.3`, `P4.4`)

- [x] **P4.3 · Capstone, lesson 64** · Depends on: P4.2
  - [x] The key-value store: append-only log with checksums, crash recovery
        (a test truncates the log mid-record and the store reopens cleanly),
        compaction, a line-based TCP protocol, a CLI client, concurrent
        clients, a fuzz target for the log reader, and a benchmark.
  - [x] The chapter walks through the design decisions in order, so a
        learner can build it themselves from the chapter before reading the
        full source.
  - Evidence: Lesson 64 `64-capstone-key-value-store` (`31561ca`) built across 6 clean modules (`src/log.rs` IEEE CRC-32 checksummed binary codec + exhaustive byte-boundary truncation tests + `proptest` invariants + `fuzz_log_bytes`; `src/store.rs` `KvStore` with `Durability::Fsync`/`Buffered`, torn-tail crash recovery on `open`, and Windows-safe atomic `compact`; `src/protocol.rs` line-based wire protocol; `src/server.rs` concurrent `tokio` `KvServer` with `JoinSet` graceful shutdown, `spawn_blocking` storage isolation, bounded line reads, and `KvClient`; `src/lib.rs` `run_demo` + `Instant`/`black_box` `run_benchmark`; `src/main.rs` thin `clap` CLI), 7 integration tests in `tests/capstone_integration.rs` (mid-record crash recovery, mid-log CRC corruption, compaction, 8 concurrent TCP clients + restart persistence, malformed protocol resilience, client error handling, benchmark), standalone `fuzz/` target `kv_log` + 4 committed binary seeds wired into `xtask fuzz kv_log` and `.github/workflows/verify.yml`, 3 self-checking exercises + solutions, 4 quiz questions, glossary entries, and a 5-step design-first chapter.
  - CI: green (`verify` `48451359633` on `8c20873`: `ubuntu-latest`, `macos-latest`, `windows-latest`, `miri`, and Linux `fuzz` running both `parse_ini` and `kv_log` for 20,000 runs all passed).

- [x] **P4.4 · Whole-course review** · Depends on: P4.3
  - [x] Read lessons 1-64 in order; fix forward references, terminology
        drift and difficulty jumps. Check every bridge link to the C course
        (`D-12`) still points at a real lesson there.
  - Evidence: Audited all 64 lessons, 64 chapters, 192 exercises/solutions, 64 quizzes (256 questions), 249 glossary terms, and all 27 C-course bridge links against `../c-from-the-ground-up/src/chapters/` (`8c20873`: 0 broken bridge links, 7/7 planned `D-12` bridges verified, 0 bare `.unwrap()` calls outside Lesson 22 across all 64 lessons and 192 solutions, 0 forward-reference feature violations, 0 missing banners or non-ASCII comment slips). Normalized 7 lesson/chapter/SUMMARY titles (Lessons 9, 18, 27, 28, 46, 53, 56), fixed 5 alphabetical-order slips in `src/glossary.md`, updated `src/index.md` for all 64 lessons, and added the 30th checked compile-fail example (`lessons/23-result-and-errors/compile_fail/E0277-question-mark-in-unit-main.rs` + captured diagnostic embedded in `src/chapters/23-result-and-errors.md`).
  - CI: green (`verify` `48451359633` on `8c20873`: `ubuntu-latest`, `macos-latest`, `windows-latest`, `miri`, and Linux `fuzz` all passed; 64 lessons, 274 lesson tests, 21 `xtask` tests, 30 compile-fail examples, 192 exercises, 256 quiz questions, 112 run cases, 68 book pages / 3029 internal links, `cargo deny --locked check`).

### Archived handoff entry (2026-12-10)

**2026-12-10 · Closed Phase 3 after 3-OS + 100x nightly CI and built Part 7 Under the Hood (`P4.1`, Lessons 54-58).** Confirmed 3-OS + Miri CI (`verify` `48431472905`) and 100/100 Part 6 concurrency stress (`nightly` `48431471536`) green on `93766da`, archived `P3.2` to `docs/build-history.md`, and marked Phase 3 closed (`fa1ea0d`). Built and committed all 5 lessons of Part 7 one commit per lesson (`a01a8cd` `54-unsafe-rust` overriding `unsafe_code = "forbid"` with documented `// SAFETY:` invariants, raw pointers, sound `split_at_mut_custom`/`swap_indices`/`checked_read` wrappers, `E0133` compile-fail + capture, and Miri; `1a43afc` `55-calling-c-from-rust` pinning `cc =1.13.0` and auditing `find-msvc-tools`/`shlex` in `deny.toml`, compiling `c_src/stats.c` via `build.rs` with a macOS `/usr/bin/ar` guard when Homebrew GNU binutils `ar` is earlier in `PATH`, `unsafe extern "C"`, `#[repr(C)]`, `CString`/`CStr`, `COwnedString` `Drop` guard, and `src/setup.md` C-compiler notes; `5deabe6` `56-calling-rust-from-c` exporting `#[unsafe(no_mangle)] pub unsafe extern "C"` functions from a `staticlib` with `include/rust_metrics.h`, `c_host/main.c`, `catch_unwind` panic boundaries, symmetric `CString::into_raw`/`from_raw`, real C-host compile/link/run integration test `tests/c_host_link.rs`, and C course Lessons 31-32 bridge; `e490eb3` `57-declarative-macros` covering `macro_rules!`, fragment specifiers, repetitions with optional trailing commas, hygiene, single evaluation, and when functions beat macros; `dd9ba30` `58-memory-layout-and-performance` covering `size_of`/`align_of`, padding and `repr(Rust)` vs `repr(C)` ordering, niche optimization, `Vec` growth/preallocation, buffer reuse + `Cow<'_, str>`, and `Instant` + `black_box`). Tooling notes: gated only C-object/subprocess tests in Lessons 55-56 with `#[cfg(not(miri))]` so `cargo xtask check-miri` verifies all pure-Rust `unsafe` helpers and all Lesson 56 `extern "C"` exports under Miri; used `/MD` for MSVC `cl.exe` in `tests/c_host_link.rs` to match Rust's dynamic CRT. Local macOS passed `cargo xtask check-miri nightly-2026-12-06` (3/3 unsafe lessons) and `cargo xtask verify` 9/9 (236 lesson unit/integration/doc tests, 19 `xtask` tests, 29 compile-fail examples, 174 exercises, 232 quiz questions, 101 run cases, 62 book pages / 2735 internal links, `cargo deny`). **Next:** confirm 3-OS `verify.yml` (especially Linux/macOS/Windows MSVC for Lessons 55-56 and `miri` for Lessons 54-56) green on `main`, tick/archive `P4.1`, then start `P4.2` (Part 8: The Toolsmith Path, Lessons 59-63 starting with `59-clippy-and-rustfmt`) or `W1` (website).

## 2026-12-10 (Part 8 Toolsmith lessons verified on 3-OS CI + Miri + Linux fuzz)

### Phase 4 step completed (`P4.2`)

- [x] **P4.2 · Part 8 lessons 59-63** · Depends on: P4.1
  - [x] Lessons 59-63 as in [the curriculum](#part-8--the-toolsmith-path-lessons-59-64).
  - [x] Lesson 62 shows Miri catching the deliberately broken variant
        (built only with a feature flag, so the normal build stays sound).
  - [x] Lesson 63's fuzz target runs in CI for a fixed number of inputs on
        Linux; any crash it ever found is a regression test.
  - Evidence: Lessons 59-63 committed individually (`e4a4d5f` Lesson 59 `59-clippy-and-rustfmt`, `902601a` Lesson 60 `60-debugging`, `b25735a` Lesson 61 `61-benchmarking-and-profiling`, `0a8ce2c` Lesson 62 `62-miri-and-undefined-behavior` with sound `MaybeUninit`/raw-pointer wrappers + opt-in `--features ub-demo` UB detection in `xtask check-miri`, `3e91b87` + `7665905` Lesson 63 `63-fuzzing-and-property-tests` pinning `proptest =1.12.0` and adding `cargo xtask fuzz parse_ini` + Linux `fuzz` CI job). Fixed prebuilt Linux musl `cargo-fuzz` default target in `xtask/src/main.rs` (`74f9972`) by querying `rustc +<toolchain> -vV` and passing `--target <host>` to `cargo fuzz run` (with unit test and `AGENTS.md` pitfall note).
  - CI: green (`verify` `48448349736` on `74f9972`: `ubuntu-latest`, `macos-latest`, `windows-latest`, `miri` including Lesson 62 sound + `ub-demo` UB catch, and Linux `fuzz` running `parse_ini` for 20,000 runs all passed).

### Archived handoff entry (2026-12-09)

**2026-12-09 · Archived `P3.1` after 3-OS CI and built Part 6 Fearless Concurrency (`P3.2`, Lessons 47-53).** Confirmed 3-OS + Miri CI green on `48b7349` (`verify` `48421800112`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` passed) and archived `P3.1` to `docs/build-history.md` (`34d3189`). Built and committed all 7 lessons of Part 6 one commit per lesson (`db5f93f` `47-threads` with `thread::spawn`, `JoinHandle::join`, `move`, `thread::scope`, `E0373`, and C Lesson 30 bridge; `67c9acb` `48-channels` with `mpsc`, multi-producer fan-in, bounded `sync_channel`, and per-worker channel pool avoiding `Arc`/`Mutex` forward refs; `ccb5fdc` `49-shared-state` with `Arc`, `Mutex`, `RwLock`, `AtomicUsize`, deadlock-free ordered transfers, and `E0277` `Rc`-not-`Send`; `3b15bd4` `50-send-and-sync` with compile-time `Send + Sync` assertions, work-stealing parallel file analyzer, and C Lesson 30 bridge; `4831a72` `51-async-basics` pinning `tokio =1.54.1` with minimal features (`rt`, `rt-multi-thread`, `macros`, `net`, `io-util`, `sync`, `time`) and auditing its 7 transitive crates in `deny.toml`; `031cde6` `52-async-networking` with framed TCP echo server/client, ephemeral port binding, silent-peer timeout test, `watch` graceful shutdown, and C Lesson 26 bridge; `b743ae8` multi-file `53-chat-server` Part 6 project with `tokio::sync::broadcast`, nicknames, `/who`, `/quit`, deterministic 3-client integration test `tests/chat_integration.rs`, and `.github/workflows/nightly.yml` running all Part 6 tests 100 times in a loop). Local macOS passed 100/100 Part 6 stress runs and `cargo xtask verify` 9/9 (215 lesson unit/integration/doc tests, 19 `xtask` tests, 28 compile-fail examples, 159 exercises, 212 quiz questions, 96 run cases, 57 book pages / 2496 internal links, `cargo deny`). **Next:** confirm 3-OS `verify.yml` and `nightly.yml` 100x stress run green on `main`, tick/archive `P3.2` and close Phase 3, then start `P4.1` (Part 7: Under the Hood, Lessons 54-58 starting with `54-unsafe-rust` + `E0133` + Miri) or `W1` (website).

## 2026-12-10 (Part 7 verified on 3-OS CI including Windows MSVC + Miri)

### Phase 4 step completed (`P4.1`)

- [x] **P4.1 · Part 7 lessons 54-58** · Depends on: P3.2
  - [x] Lessons 54-58 as in [the curriculum](#part-7--under-the-hood-lessons-54-58).
  - [x] Lessons 54-56 (and 62, in `P4.2`) override `unsafe_code = "forbid"` in their own
        `Cargo.toml` with a comment, and every `unsafe` block has a
        `// SAFETY:` comment that states the invariant.
  - [x] Lessons 55 and 56 build and run on Linux, macOS and Windows (MSVC);
        the setup chapter says which C compiler each OS needs.
  - Evidence: Lessons 54-58 committed individually (`a01a8cd` Lesson 54 `54-unsafe-rust` overriding `unsafe_code = "forbid"` with documented `// SAFETY:` invariants, sound `split_at_mut_custom`/`swap_indices`/`checked_read` wrappers, `E0133` compile-fail example + capture, Miri-verified; `1a43afc` Lesson 55 `55-calling-c-from-rust` pinning `cc =1.13.0` and auditing `find-msvc-tools`/`shlex` in `deny.toml`, compiling `c_src/stats.c` via `build.rs`, `unsafe extern "C"`, `#[repr(C)]`, `CString`/`CStr`, `COwnedString` `Drop` guard, and `src/setup.md` C-compiler notes; `5deabe6` Lesson 56 `56-calling-rust-from-c` exporting `#[unsafe(no_mangle)] pub unsafe extern "C"` functions from a `staticlib` with `include/rust_metrics.h`, `c_host/main.c`, `catch_unwind` panic boundaries, symmetric `CString::into_raw`/`from_raw` ownership, cross-platform C-host compile/link/run integration test `tests/c_host_link.rs`, and C course Lessons 31-32 bridge; `e490eb3` Lesson 57 `57-declarative-macros` covering `macro_rules!`, fragment specifiers, repetitions with optional trailing commas, macro hygiene, single evaluation, and functions-vs-macros; `dd9ba30` Lesson 58 `58-memory-layout-and-performance` covering `size_of`/`align_of`, padding and `repr(Rust)` vs `repr(C)` ordering, niche optimization, `Vec` growth/preallocation, buffer reuse + `Cow<'_, str>`, and `Instant` + `black_box`). Fixed Windows 32KB `CreateProcess` command-line limit (`os error 206`) in `xtask/src/main.rs` (`dc97a3a`) by checking `exercises/` and `solutions/` in bounded relative-path `rustfmt` batches (skipping `target/`). Local macOS passed `cargo xtask check-miri nightly-2026-12-06` (3/3 unsafe lessons) and `cargo xtask verify` 9/9.
  - CI: green (`verify` `48442825471` on `dc97a3a`: `ubuntu-latest`, `macos-latest`, `windows-latest` including Windows MSVC `cl.exe` build/link for Lessons 55-56, and `miri` all passed).

### Archived handoff entry (2026-12-09)

**2026-12-09 · Closed Phase 2 and built Part 5 Building Programs (`P3.1`, Lessons 39-46).** Confirmed 3-OS + Miri CI green on `84e05fb` (`verify` `48365512688`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` passed), archived `P2.2`/`P2.3` to `docs/build-history.md`, and marked Phase 2 closed (`5bc5229`). Built and committed all 8 lessons of Part 5 one commit per lesson (`6f138d3` `39-testing` with unit tests, `tests/integration.rs`, runnable doc tests, `#[should_panic]`, `impl BufRead`, and C Lesson 38 bridge; `0f135a2` `40-error-types` explaining crates.io/`Cargo.toml`/`Cargo.lock`/docs.rs and pinning `thiserror =2.0.21` and `anyhow =1.0.105`; `1e91713` `41-command-line-arguments` pinning `clap =4.6.10` with `derive` and C Lesson 15 bridge; `42f2831` `42-files-and-io` with `Path`/`PathBuf`, `BufReader`/`BufWriter`+`flush()`, real-file/missing-file run cases, and C Lesson 14 bridge; `c6c7f42` `43-serialization` pinning `serde =1.0.230`/`serde_json =1.0.157` to persist Lesson 28's `ContactBook`; `6b33a3b` `44-build-your-own-grep` with `IsTerminal`+`NO_COLOR`, sorted recursive traversal, binary-safe streaming, 0/1/2 exit codes, and C Lesson 27 bridge; `0454b8f` `45-parsing-text-formats` exposing fuzz-ready `parse_ini(&str)` with 1-based line/col spans, tests covering all 10 `ParseError` variants, and C Lesson 34 bridge; `8fee291` multi-file `46-todo-app` Part 5 project combining `clap` subcommands, `thiserror`, `anyhow`, `serde_json`, and end-to-end integration tests). Tooling choices: audited the exact transitive dependencies of the 5 Part 5 `Q-3` crates in `deny.toml` (keeping `xtask/src/run.rs` strictly enforcing direct deps against the 8 `Q-3` crates), and updated `xtask/src/exercises.rs` to pre-fetch `exercises/Cargo.toml --locked`, copy `exercises/Cargo.lock`, and reuse two strictly separate temp target dirs (`starter_target` vs `solution_target`) so external-crate exercises check offline without starter/solution mtime collisions. Local macOS `cargo xtask verify` passed 9/9 (181 lesson unit/integration/doc tests, 19 `xtask` tests, 26 compile-fail examples, 138 exercises, 184 quiz questions, 87 run cases, 50 book pages / 2188 internal links, `cargo deny`). **Next:** confirm 3-OS CI green on `main` (including Windows real-file run cases for Lessons 42-46), tick and archive `P3.1`, then start `P3.2` (Part 6: Fearless Concurrency, Lesson 47 `47-threads` onward) or `W1` (the website).

## 2026-12-09 (Phase 3 closed)

### Phase 3 step completed (`P3.2`)

- [x] **P3.2 · Part 6 lessons 47-53** · Depends on: P3.1
  - [x] Lessons 47-53 as in [the curriculum](#part-6--fearless-concurrency-lessons-47-53).
  - [x] Concurrency tests are deterministic: no sleeps used as
        synchronisation; every wait has a timeout; run 100 times in a loop
        in CI's nightly job without a failure.
  - [x] Lesson 53's integration test starts the server on a free port,
        connects several clients and checks broadcast, nicknames and
        disconnects, on all three OSes.
  - Evidence: Lessons 47-53 committed individually (`db5f93f` Lesson 47 `47-threads` + `E0373` + C Lesson 30 bridge, `67c9acb` Lesson 48 `48-channels` with `mpsc` fan-in, bounded `sync_channel`, and fixed-size worker pool, `ccb5fdc` Lesson 49 `49-shared-state` + `E0277` `Rc`-not-`Send` + ordered-lock deadlock prevention, `3b15bd4` Lesson 50 `50-send-and-sync` with compile-time marker assertions and work-stealing parallel file analyzer + C Lesson 30 bridge, `4831a72` Lesson 51 `51-async-basics` pinning `tokio =1.54.1` and auditing its 7 transitive crates in `deny.toml`, `031cde6` Lesson 52 `52-async-networking` with TCP echo server/client, framing, silent-peer timeout test, `watch` graceful shutdown, and C Lesson 26 bridge, `b743ae8` multi-file Lesson 53 `53-chat-server` Part 6 project with `protocol`/`server`/`lib`/`main`/`tests/chat_integration.rs` + `.github/workflows/nightly.yml`). Local macOS passed 100/100 back-to-back iterations of all 7 Part 6 test suites (zero sleeps for synchronization, every wait bounded by timeout) and `cargo xtask verify` 9/9 (215 lesson unit/integration/doc tests, 19 `xtask` tests, 28 compile-fail examples, 159 exercises, 212 quiz questions, 96 run cases, 57 book pages / 2496 internal links, `cargo deny --locked check`).
  - CI: green (`verify` `48431472905` on `93766da`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed; `nightly` `48431471536` on `93766da`: 100/100 Part 6 concurrency stress iterations passed).

## 2026-12-09 (Part 5 verified on 3-OS CI)

### Phase 3 step completed (`P3.1`)

- [x] **P3.1 · Part 5 lessons 39-46** · Depends on: P2.3
  - [x] Lessons 39-46 as in [the curriculum](#part-5--building-programs-lessons-39-46).
  - [x] Lesson 40 explains crates.io, `Cargo.toml` dependencies, `Cargo.lock`
        and docs.rs before using `thiserror` and `anyhow`.
  - [x] Lessons 42-46 work on Windows paths and line endings (CI's Windows job
        runs their run cases on real files).
  - [x] Lesson 45's parser exposes a function the lesson 63 fuzz target will
        call, and has tests for every error message.
  - Evidence: Lessons 39-46 committed individually (`6f138d3` Lesson 39 `39-testing` with unit/integration/doc tests + `#[should_panic]` + `impl BufRead` + C Lesson 38 bridge, `0f135a2` Lesson 40 `40-error-types` introducing crates.io/`Cargo.toml`/`Cargo.lock`/docs.rs + pinned `thiserror =2.0.21` and `anyhow =1.0.105` + `xtask/src/exercises.rs` separate starter/solution target caching, `1e91713` Lesson 41 `41-command-line-arguments` + pinned `clap =4.6.10` derive + C Lesson 15 bridge, `42f2831` Lesson 42 `42-files-and-io` + real-file/missing-file run cases + C Lesson 14 bridge, `c6c7f42` Lesson 43 `43-serialization` + pinned `serde =1.0.230`/`serde_json =1.0.157` persisting Lesson 28's `ContactBook`, `6b33a3b` Lesson 44 `44-build-your-own-grep` with `IsTerminal`/`NO_COLOR`, sorted recursive traversal, binary-safe streaming, Unix 0/1/2 exit codes + C Lesson 27 bridge, `0454b8f` Lesson 45 `45-parsing-text-formats` with fuzz-ready `parse_ini(&str)` and tests for all 10 `ParseError` variants + C Lesson 34 bridge, `8fee291` multi-file Lesson 46 `46-todo-app` Part 5 project with `model`/`storage`/`cli`/`lib`/`main`/`tests/cli_workflow.rs` and 5 real-JSON run cases). Local macOS `cargo xtask verify` passed 9/9 (181 lesson unit/integration/doc tests, 19 `xtask` tests, 26 compile-fail examples, 138 exercises, 184 quiz questions, 87 run cases, 50 book pages / 2188 internal links, `cargo deny --locked check`).
  - CI: green (`verify` `48421800112` on `48b7349`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed).

## 2026-12-09 (Phase 2 closed)

### Phase 2 steps completed (`P2.2`, `P2.3`)

- [x] **P2.2 · Part 4 lessons 29-38** · Depends on: P2.1
  - [x] Lessons 29-38 as in [the curriculum](#part-4--abstraction-lessons-29-38).
  - [x] Lesson 34 rewrites at least three loops from earlier lessons as
        iterator chains and shows both versions agree with a test.
  - [x] Lesson 38's parser has tests for precedence, parentheses, unary
        minus, division by zero and every error message.
  - Evidence: Lessons 29-38 committed individually (`a319b4b` Lesson 29 `29-generics`, `260d583` Lesson 30 `30-traits` + `E0277`, `316e352` Lesson 31 `31-trait-objects` + `E0038`, `84b3f53` Lesson 32 `32-closures` + C Lesson 18 bridge, `d908a78` Lesson 33 `33-iterators`, `9b41239` Lesson 34 `34-iterator-adapters` rewriting Lessons 5, 8, and 24 loops with agreement tests and direct laziness proof, `fd04aee` Lesson 35 `35-lifetimes-in-depth` + `E0106`, `9749430` Lesson 36 `36-smart-pointers` + `E0072` + `RefCell` runtime borrow panic quiz + C Lesson 20 bridge, `18356f5` Lesson 37 `37-standard-traits` + `E0369`, `e554d4e` multi-file Lesson 38 `38-expression-calculator` Part 4 project with lexer/recursive-descent parser/Eval trait/Display CalcError, tests covering precedence, associativity, parentheses, unary minus, division by zero, and all 8 error variants, 4 valid/garbage+CRLF/EOF run cases, and C course Lesson 16 bridge). Local `cargo xtask verify` passed 9/9 (139 lesson tests, 19 `xtask` tests, 26 compile-fail examples, 114 exercises, 152 quiz questions, 58 run cases, 42 book pages / 1829 internal links, `cargo deny`).
  - CI: green (`verify` `48365512688` on `84e05fb`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed).

- [x] **P2.3 · Review pass for Parts 3-4** · Depends on: P2.2
  - [x] As `P1.3`, for lessons 19-38, plus: every trait or generic idea is
        introduced with a concrete non-generic example first.
  - Evidence: `0ba58d3` — audited Lessons 19-38, chapters, exercises, solutions, quizzes, glossary, C bridge links, and `Run It` outputs: verified zero forward references across Lessons 19-38, verified every UPPERCASE glossary term is defined, verified exact character-for-character `Run It` stdout matches on all 17 non-interactive lessons (and valid/garbage+CRLF/EOF `check-run` cases on interactive Lessons 23, 28, and 38), verified all 17 C course bridge URLs against `../c-from-the-ground-up/src/SUMMARY.md`, verified every trait/generic concept in Lessons 29-37 starts with a concrete non-generic example first, replaced Unicode box-drawing characters with plain ASCII in Lessons 27 and 28 chapters, upgraded plain-text forward references in Lessons 30 and 31 to chapter links, and verified 9/9 local `cargo xtask verify`.
  - CI: green (`verify` `48365512688` on `84e05fb`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed).

## 2026-12-09 (Part 3 verified on 3-OS CI)

### Phase 2 step completed (`P2.1`)

- [x] **P2.1 · Part 3 lessons 19-28** · Depends on: P1.3
  - [x] Lessons 19-28 as in [the curriculum](#part-3--modeling-data-lessons-19-28).
  - [x] From lesson 23 on, no lesson panics on bad input or a missing file
        (AGENTS.md section 8); run cases prove it.
  - [x] Lesson 27 is the first multi-file lesson; its chapter includes every
        file and explains how Cargo found each one.
  - Evidence: Lessons 19-28 committed individually (`ccc967a` Lesson 19 `19-structs` with C course Lesson 12 bridge, `ee1c980` Lesson 20 `20-methods` + `E0599`, `46f26de` Lesson 21 `21-enums-and-match` + `E0004` + C course Lesson 23 bridge, `8bd0c13` Lesson 22 `22-option` with runtime `unwrap()` panic quiz, `eb09e42` Lesson 23 `23-result-and-errors` with 5 valid/CRLF/garbage/zero-people/EOF run cases exiting cleanly via `main() -> Result<(), String>`, `5fa812d` Lesson 24 `24-vectors` + `E0502`, `7f95613` Lesson 25 `25-hash-maps` + C course Lesson 28 bridge, `86e3880` Lesson 26 `26-patterns-in-depth`, `4fcc06c` multi-file Lesson 27 `27-modules-and-visibility` embedding `src/lib.rs`, `src/catalog.rs`, `src/formatting.rs`, `src/main.rs` + `E0603`/`E0616` + C course Lesson 31 bridge, `941bbeb` multi-file Lesson 28 `28-contact-book` Part 3 project with 4 CRUD/garbage+CRLF/EOF run cases). Local `cargo xtask verify` passed 9/9 (102 lesson tests, 19 `xtask` tests, 21 compile-fail examples, 84 exercises, 112 quiz questions, 45 run cases, 32 book pages / 1374 internal links, `cargo deny`).
  - CI: green (`verify` `48354972133` on `b7aa2ce`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed).

## 2026-12-09 (Phase 1 closed)

### Phase 1 steps completed (`P1.2`, `P1.3`)

- [x] **P1.2 · Part 2 lessons 10-18** · Depends on: P1.1
  - [x] Lessons 10-18 as in [the curriculum](#part-2--ownership-lessons-10-18).
  - [x] Every ownership idea has an ASCII diagram in the comments showing
        the stack and the heap before and after (`D-11`), and the chapter
        shows the same diagram.
  - [x] Lesson 18 contains no `clone()` that is not needed, checked by a
        test that runs Clippy's `redundant_clone` lint on it.
  - Evidence: Lessons 10-18 committed individually (`8ceb124` Lesson 10 `10-stack-and-heap`, `2d3522e` Lesson 11 `11-ownership-and-moves` + `E0382`, `75a516a` Lesson 12 `12-borrowing` + `E0596`, `9c49119` Lesson 13 `13-mutable-references` + `E0499`/`E0502`, `804424f` Lesson 14 `14-slices` + `E0502`, `3e6d992` Lesson 15 `15-copy-and-clone` + `E0505`, `e947d93` Lesson 16 `16-lifetimes-first-look` + `E0106`/`E0597`, `c73dc04` Lesson 17 `17-drop-and-cleanup` + `E0507`, `a1390e4` Lesson 18 `18-text-statistics` with `xtask` test `lesson_18_has_no_redundant_clones` running `clippy::redundant_clone` in an isolated target dir). Local `cargo xtask verify` passed 9/9 (64 lesson tests, 19 `xtask` tests, 16 compile-fail examples, 54 exercises, 72 quiz questions, 28 run cases, 22 book pages / 930 internal links, `cargo deny`).
  - CI: green (`verify` `48326753869` on `efaf379`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed).

- [x] **P1.3 · Review pass for Parts 1-2** · Depends on: P1.2
  - [x] Read lessons 1-18 in order as a beginner: list every term used
        before it is explained and every forward reference, then fix them.
  - [x] Check the glossary covers every UPPERCASE term, and every
        "Before you start" line names the right lessons.
  - [x] Record findings and fixes in the handoff log.
  - Evidence: `d759592` — audited Lessons 1-18, chapters, quizzes, Run It outputs (all 15 non-interactive lessons matched character-for-character; interactive Lessons 6, 9, 18 checked with valid/garbage/EOF inputs), and glossary; added missing `Panic` glossary entry (Lesson 3), removed `Copy` forward reference in Lesson 8 quiz, added `#[test]`/`assert_eq!` one-line reminders to Lessons 5-18 and `Vec::new()` test buffer notes to Lessons 9 and 18, tightened `Before you start` links in Lessons 15 and 17, and verified 9/9 local `cargo xtask verify`.
  - CI: green (`verify` `48326753869` on `efaf379`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed).

## 2026-12-09

### Phase 1 step completed (`P1.1`)

- [x] **P1.1 · Part 1 lessons 2-9** · Depends on: P0.6
  - [x] Lessons 2-9 as in [the curriculum](#part-1--first-steps-lessons-1-9),
        one commit per lesson, each meeting the definition of done.
  - [x] Lesson 6 establishes the input-handling pattern (`read_line`,
        `trim`, `parse`, `match`, EOF) that later lessons reuse without
        re-explaining; its run cases cover good input, garbage, an empty
        line and EOF.
  - [x] Lesson 9's random number generator is explained, deterministic in
        tests (a seed parameter), and its quiz is fully covered by run cases.
  - Evidence: Lessons 2-9 committed individually (`9391543` Lesson 2 `02-variables-and-mutability`, `e2efa6a` Lesson 3 `03-numbers-and-types`, `7ade597` Lesson 4 `04-functions-and-expressions`, `4de72a4` Lesson 5 `05-control-flow`, `ebb0a55` Lesson 6 `06-reading-input`, `dfe3d0b` `rust-src` diagnostic path normalization, `8c4a4b4` secondary `:::` diagnostic path normalization, `07e4c10` Lesson 7 `07-strings`, `2295e01` Lesson 8 `08-tuples-and-arrays`, `5074289` Lesson 9 `09-times-table-quiz`, `5e82846` C course bridge link fixes for Lessons 7-8); `cargo xtask verify` passed all 9 gates (36 lesson tests, 18 `xtask` self-tests, 7 compile-fail examples, 27 exercises, 36 quiz questions, 17 run cases including Lesson 9's 5 deterministic/garbage/CRLF/EOF cases, 13 book pages / 538 internal links, `cargo deny`).
  - CI: green (`verify` `48318367605` on `5074289`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed).

### Archived handoff entries

**2026-12-09 · Archived `P2.1`, completed Part 4 Abstraction (`P2.2`, Lessons 29-38), and completed Parts 3-4 review pass (`P2.3`).** Confirmed 3-OS + Miri CI green on `b7aa2ce` (`verify` `48354972133`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` all passed) and archived `P2.1` to `docs/build-history.md`. Built and committed Lessons 29-38 one commit per lesson (`a319b4b` `29-generics`, `260d583` `30-traits` + `E0277`, `316e352` `31-trait-objects` + `E0038`, `84b3f53` `32-closures` + C Lesson 18 bridge, `d908a78` `33-iterators`, `9b41239` `34-iterator-adapters` rewriting Lessons 5, 8, and 24 loops with agreement tests and laziness proof, `fd04aee` `35-lifetimes-in-depth` + `E0106`, `9749430` `36-smart-pointers` + `E0072` + `RefCell` runtime borrow panic quiz + C Lesson 20 bridge, `18356f5` `37-standard-traits` + `E0369`, and `e554d4e` multi-file `38-expression-calculator` Part 4 project with lexer/recursive-descent parser/Eval trait/Display CalcError, tests for precedence, parentheses, unary minus, division by zero, and all 8 error messages, 4 valid/garbage+CRLF/EOF run cases, and C Lesson 16 bridge). Completed `P2.3` audit (`0ba58d3`) across Lessons 19-38: verified zero forward references, concrete-before-generic/trait introductions, full glossary coverage, exact `Run It` output matches on all 17 non-interactive lessons, and all 17 C course bridge links; replaced Unicode box-drawing tree diagrams with plain ASCII in Lessons 27 and 28 and linked forward references in Lessons 30 and 31. Local `cargo xtask verify` passed 9/9 (139 lesson tests, 19 `xtask` tests, 26 compile-fail examples, 114 exercises, 152 quiz questions, 58 run cases, 42 book pages / 1829 internal links, `cargo deny`). **Next:** confirm 3-OS CI green on `main`, archive `P2.2`/`P2.3` and tick Phase 2 closed, then start `P3.1` (Part 5: Building Programs, Lessons 39-46) or `W1` (the website -- all core stdlib Lessons 1-38 are now ready per `Q-8`).

**2026-12-09 · Closed Phase 1 and completed Part 3 Modeling Data (`P2.1`, Lessons 19-28).** Confirmed 3-OS + Miri CI green on `efaf379` (`verify` `48326753869`: `ubuntu-latest`, `macos-latest`, `windows-latest`, and `miri` passed), archived `P1.2`/`P1.3` to `docs/build-history.md`, and marked Phase 1 closed (`06aff86`). Built and committed Lessons 19-28 one commit per lesson (`ccc967a` `19-structs`, `ee1c980` `20-methods` + `E0599`, `46f26de` `21-enums-and-match` + `E0004`, `8bd0c13` `22-option` with runtime `Option::unwrap()` panic quiz, `eb09e42` `23-result-and-errors` with `main() -> Result<(), String>` and 5 valid/CRLF/garbage/zero/EOF run cases proving zero panics on bad input, `5fa812d` `24-vectors` + `E0502`, `7f95613` `25-hash-maps`, `86e3880` `26-patterns-in-depth`, `4fcc06c` multi-file `27-modules-and-visibility` with `lib.rs`+`catalog.rs`+`formatting.rs`+`main.rs` and `E0603`/`E0616`, and `941bbeb` multi-file `28-contact-book` Part 3 project with 4 CRUD/garbage+CRLF/EOF run cases). Verified all C course bridge links against `../c-from-the-ground-up/src/SUMMARY.md` (`12-structs`, `23-unions-and-enums`, `28-hash-table`, `31-makefiles`), kept zero forward references (using `ContactBook::empty()` to avoid `Default` before Lesson 37 and avoiding `'static`/closures/iterators), and ran `cargo xtask verify` 9/9 green (102 lesson tests, 19 `xtask` tests, 21 compile-fail examples, 84 exercises, 112 quiz questions, 45 run cases, 32 book pages / 1374 internal links, `cargo deny`). **Next:** confirm 3-OS CI green on `main`, archive `P2.1`, and start `P2.2` (Part 4: Abstraction, Lesson 29 `29-generics` through Lesson 38 `38-expression-calculator`) or `W1`.

**2026-12-09 · Completed Part 2 Ownership (`P1.2`, Lessons 13-18) and Parts 1-2 review pass (`P1.3`).** Built and committed Lessons 13-18 one commit per lesson (`9c49119` `13-mutable-references` with `E0499`/`E0502`, `804424f` `14-slices` with `E0502` on `String::clear()` while a `&str` slice is alive to avoid forward-referencing `Vec` before Lesson 24, `3e6d992` `15-copy-and-clone` with `E0505`, `e947d93` `16-lifetimes-first-look` with `E0106`/`E0597`, `c73dc04` `17-drop-and-cleanup` with `E0507` and C course Lesson 13 bridge link, and `a1390e4` `18-text-statistics` Part 2 capstone with valid, garbage+CRLF, and EOF run cases plus `xtask` test `lesson_18_has_no_redundant_clones` running `clippy::redundant_clone` in an isolated temp target dir). Completed `P1.3` audit (`d759592`) across Lessons 1-18, chapters, quizzes, Run It outputs, and glossary: added missing `Panic` glossary entry (Lesson 3), removed `Copy` forward reference from Lesson 8 quiz, added `#[test]`/`assert_eq!` one-line reminders to Lessons 5-18 and `Vec::new()` test-sink notes to Lessons 9 and 18, and tightened `Before you start` links in Lessons 15 and 17. Local `cargo xtask verify` passed 9/9 (64 lesson tests, 19 `xtask` tests, 16 compile-fail examples, 54 exercises, 72 quiz questions, 28 run cases, 22 book pages / 930 internal links, `cargo deny`). **Next:** confirm 3-OS CI green on `main`, archive `P1.2`/`P1.3` and tick Phase 1, then start `P2.1` (Part 3: Modeling Data, Lesson 19 `19-structs` onward) or `W1`.

**2026-12-09 · Completed Part 1 (`P1.1`, Lessons 7-9) and started Part 2 Ownership (`P1.2`, Lessons 10-12).** Built and committed Lessons 7-9 one commit per lesson (`07e4c10` `07-strings` with `E0277`, `2295e01` `08-tuples-and-arrays` with runtime out-of-bounds panic quiz, `5074289` `09-times-table-quiz` Part 1 capstone with a deterministic 64-bit wrapping LCG, seed prompt, and 5 run cases covering valid, garbage+CRLF, immediate EOF, mid-quiz EOF, and custom seed). While capturing `E0277`, caught a cross-OS path leak on secondary `:::` standard-library spans in `xtask/src/compile_fail.rs`; fixed with a failing-first unit test in `8c4a4b4`. Verified exact C From The Ground Up bridge slugs and updated Lessons 7-8 in `5e82846`. Confirmed 3-OS + Miri CI green on `5074289` (`verify` `48318367605`) and archived `P1.1` to `docs/build-history.md`. Started `P1.2` with Lessons 10-12 (`8ceb124` `10-stack-and-heap`, `2d3522e` `11-ownership-and-moves` + `E0382`, `75a516a` `12-borrowing` + `E0596`), each with matching before/after stack-and-heap ASCII diagrams in comments and chapters; `cargo xtask verify` passed 9/9 locally (12 lessons, 9 compile-fail examples, 36 exercises, 48 quiz questions, 20 run cases, 16 book pages / 671 internal links), and CI `48319817183` passed `ubuntu-latest`, `windows-latest`, and `miri` (`macos-latest` queued). Note: non-blocking `watch (stable)`/`watch (beta)` reported stdlib line-number drift in `E0284`/`E0277` `.txt` captures on newer rustc (all code/test/error-code gates passed), indicating a routine toolchain bump will be due once two weeks have passed per AGENTS.md section 18. **Next:** continue `P1.2` with Lesson 13 (`13-mutable-references`, `E0499`, `E0502`) through Lesson 18 (`18-text-statistics`), then `P1.3`.

**2026-12-06 · Verified Phase 0 on three OSes and built Part 1 Lessons 2-6 (`P1.1`).** Archived `P0.1`-`P0.4` and `P0.6` to `docs/build-history.md` after `verify` run `47687459966` went 6/6 green (`84c3229`; `P0.5` Pages deploy built the book cleanly in run `47687572697` and awaits only the owner enabling GitHub Pages). Added Lessons 2-6 one commit per lesson (`9391543`, `e2efa6a`, `7ade597`, `4de72a4`, `ebb0a55`): variables/mutability (`E0384`), numbers/types (`E0308` + debug overflow panic quiz), functions/expressions (`E0308`, `E0061`), control flow, and Lesson 6's reusable `BufRead` input-handling pattern (`E0284`, 5 run cases covering valid, garbage, empty+CRLF, EOF, and garbage-then-EOF). Caught a cross-OS `capture-errors` mismatch on `E0284` (`rust-src` local sysroot paths in standard-library notes); fixed in `dfe3d0b` by adding `rust-src` to `rust-toolchain.toml` and normalizing Unix/Windows sysroot prefixes in `xtask/src/compile_fail.rs` with a unit test and `AGENTS.md` pitfall note. `verify` run `47689664140` is green across Linux, macOS, Windows, and Miri. **Next:** continue `P1.1` with Lesson 7 (`07-strings`, `E0277`), Lesson 8 (`08-tuples-and-arrays`), and Lesson 9 (`09-times-table-quiz`).

**2026-12-06 · Built Phase 0 foundation (`P0.1`-`P0.6`) and Lesson 1 reference package.** Bootstrapped workspace (`Cargo.toml`, `rust-toolchain.toml` `1.99.1`, `rustfmt.toml`, `clippy.toml`, `deny.toml` with `Q-3` allowlist, MIT `LICENSE`, contributor/security docs, issue forms, `docs/build-history.md`). Built zero-dependency `xtask` (`std`-only JSON & TOML parsers, capped process runner, `check-compile-fail`, `capture-errors`, `check-exercises`, `check-quizzes`, `check-run`, `check-book` with HTML link/anchor checker, `mdbook-preprocess` for mdBook 0.5, and `check-miri` pinned to `nightly-2026-12-06`), three-OS CI (`verify.yml`, `audit.yml`, `deploy.yml`), mdBook skeleton (`book.toml`, `src/SUMMARY.md`, `index.md`, `setup.md`, `glossary.md`), and Lesson 1 (`lessons/01-hello-world`, `E0423` compile-fail + capture, 3 exercises + worked solutions in `exercises/` and `solutions/`, 4-question compiler-checked quiz, chapter). Tooling choices: kept `xtask` pure `std` so `Cargo.lock` stays dependency-free across Parts 1-4 and `deny.toml` enforces the exact `Q-3` allowlist; matched `exercises/Cargo.toml` with `members = ["[0-9][0-9]-*/*"]` + `exclude = ["target"]` after manual testing caught `*/*` matching `exercises/target/debug`; gave each exercise scratch check its own temp target dir to prevent Cargo mtime collisions. **Next:** verify 3-OS CI green on `main`, tick `P0.6` after checking Linux/Windows logs, and start `P1.1` (Lesson 2).

**2026-12-05 · Plan written.** Cloned the empty repository and wrote
`README.md`, `AGENTS.md` and `BUILD.md`, modelled on C From The Ground Up's
documents and the maintainer's newer trackers.
Reproduced every planned compiler error code with `rustc 1.99.1` (edition
2024); `parse()` without a type gives `E0284`, not `E0282`, and the
curriculum uses the verified codes. Confirmed with the rustdoc documentation
that doctest `compile_fail` checks error codes only on nightly, which is why
`P0.3` builds its own checker. **Next:** `P0.1`.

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
