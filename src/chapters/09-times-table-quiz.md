# Lesson 9: Times-Table Quiz

> **What you'll learn:** combining everything from Part 1 -- variables, constants, wrapping arithmetic, functions, control flow, resilient input reading, strings, tuples, and arrays -- into a complete interactive program driven by a small deterministic pseudorandom number generator.
>
> **Before you start:** [Lessons 1-8](08-tuples-and-arrays.md).

This is the first **project lesson** in the course. It introduces no new syntax;
instead, it pulls every tool from Part 1 together into a small, well-tested
command-line quiz that never hangs on EOF, never crashes on bad input, and
produces repeatable questions for any chosen seed.

## A Tiny Deterministic PRNG

Rust's standard library does not ship a random number generator (Part 5 shows
how to use crates for real projects). For a practice quiz, we can write a tiny
**pseudorandom number generator** (a 64-bit Linear Congruential Generator) in
three lines using the wrapping arithmetic from Lesson 3:

```rust,noplayground
fn next_state(state: u64) -> u64 {
    state
        .wrapping_mul(LCG_MULTIPLIER)
        .wrapping_add(LCG_INCREMENT)
}
```

Two details make this work well:

1. **Wrapping arithmetic is intentional.** Plain `*` and `+` would panic on
   overflow in debug builds; `.wrapping_mul()` and `.wrapping_add()` wrap
   cleanly modulo `2^64` in every build mode.
2. **A `seed` makes tests deterministic.** Passing the same starting **seed**
   (`42`, `7`, or any `u64`) always generates the exact same five `(a, b)`
   multiplication pairs in `build_questions(seed)`. That lets unit tests and
   CI run cases check the entire quiz reliably.

*(Important: an LCG like this is great for games and practice drills, never for
passwords, tokens, or cryptography.)*

## Putting Part 1 Together

Notice how each Part 1 skill carries a clean piece of the program:

- **Constants & types (Lessons 2-3):** `QUESTION_COUNT`, `DEFAULT_SEED`,
  `LCG_MULTIPLIER`, and `LCG_INCREMENT`.
- **Functions & expressions (Lesson 4):** thin `main`, focused helpers
  (`build_questions`, `read_seed`, `read_answer`, `format_scoreboard`,
  `rating_message`, `run_quiz`).
- **Control flow (Lesson 5):** `while` loops for indexed array work, `for` over
  the generated questions, `loop` with `break` and `continue` for retrying
  invalid input, and `if`/`else` expressions for choosing ratings.
- **Resilient input (Lesson 6):** `&mut impl BufRead` and `&mut impl Write`,
  `line.clear()`, `.trim()`, `.parse::<T>()`, and clean shutdown on EOF.
- **Strings (Lesson 7):** `String::from`, `.push`, and `format!` to render
  prompts and the `[O O X O O]` scoreboard.
- **Tuples & arrays (Lesson 8):** `(bool, u64)` / `(bool, u32)` return tuples
  for input results, `[(u32, u32); QUESTION_COUNT]` for the quiz questions,
  `[bool; QUESTION_COUNT]` for per-question outcomes, and `const RATINGS: [&str; 4]`.

## Full Source

```rust,noplayground
{{#include ../../lessons/09-times-table-quiz/src/main.rs}}
```

## Run It

```sh
cargo run -p l09-times-table-quiz
```

Press `Enter` at the seed prompt to use the default seed (`42`), or type any
non-negative integer to get a fresh quiz:

```text
=== Times-Table Quiz ===
Enter a seed number (or press Enter for 42): 

Starting 5-question times-table quiz (seed 42)!
Question 1/5: 4 x 3 = 12
Correct!
Question 2/5: 5 x 11 = 55
Correct!
Question 3/5: 6 x 9 = 54
Correct!
Question 4/5: 12 x 7 = 84
Correct!
Question 5/5: 10 x 12 = 120
Correct!

Score: 5 / 5 [O O O O O]
Perfect score!
```

Try typing letters, blank lines, wrong answers, or pressing `Ctrl+D` / `Ctrl+Z`
mid-quiz to confirm it handles every edge case cleanly. Run its automated tests
with:

```sh
cargo test -p l09-times-table-quiz
```

## Check Yourself

<!-- course:quiz 09-times-table-quiz -->

## Try It Yourself

### Exercise 1: Build a Wrapping LCG Step

Implement two deterministic PRNG helpers using wrapping arithmetic:
- `next_lcg_state(state: u64) -> u64`: compute
  `state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407)`.
- `roll_die(state: u64, sides: u32) -> (u64, u32)`: advance the state with
  `next_lcg_state`, then map the upper bits `(updated >> 33)` into a roll
  from `1` through `sides` inclusive (`((updated >> 33) % (sides as u64)) as u32 + 1`,
  assuming `sides >= 1`), returning `(updated, roll)`.

<!-- course:exercise 09-times-table-quiz/1-lcg-step -->

### Exercise 2: Grade Answers and Format a Scoreboard

Implement `grade_quiz`: given five multiplication pairs `questions` and
five user `answers`, check each pair (`a * b == guess`), count how many are
correct, and build a scoreboard `String` like `"[O X O O X]"` (`'O'` for
correct, `'X'` for wrong). Return `(correct_count, scoreboard)`.

<!-- course:exercise 09-times-table-quiz/2-grade-quiz -->

### Exercise 3: Score a Mini-Quiz from `BufRead`

Implement `score_from_reader`: given 3 multiplication pairs and an input
`reader: &mut impl BufRead`, read lines until you get a valid `u32` answer
for each question (ignoring blank lines and non-numeric text, and stopping
early on EOF `Ok(0)`). Return `(correct, answered)`.

<!-- course:exercise 09-times-table-quiz/3-score-from-reader -->
