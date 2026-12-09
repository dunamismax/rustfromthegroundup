//! # Lesson 9: Times-Table Quiz (Part 1 Project)
//!
//! Part 1: First Steps. First published 2026-12-09.
//!
//! A complete interactive times-table quiz combining everything from Part 1:
//! variables, constants, wrapping arithmetic, functions, control flow,
//! resilient input reading, strings, tuples, arrays, and a small hand-written
//! pseudorandom number generator with a deterministic seed.
//!
//! Run it with: `cargo run -p l09-times-table-quiz`

// --- LESSON START ---

use std::io::{self, BufRead, Write};

const QUESTION_COUNT: usize = 5;
const DEFAULT_SEED: u64 = 42;

// Constants for a classic 64-bit Linear Congruential Generator (LCG).
const LCG_MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const LCG_INCREMENT: u64 = 1_442_695_040_888_963_407;

// --- Part 1: A Tiny Deterministic Random Number Generator ---
//
// Rust's standard library intentionally leaves random number generation to
// external crates (Part 5 introduces crates). For a practice quiz, we can
// write a tiny PSEUDORANDOM NUMBER GENERATOR (PRNG) in a few lines of math.
//
// Starting from a SEED (`u64`), each step multiplies and adds two large
// constants modulo 2^64. Because we WANT wrap-around arithmetic here (Lesson 3),
// we use `.wrapping_mul()` and `.wrapping_add()` so debug builds never panic
// on overflow.
//
// Note: a simple LCG like this is great for games and quizzes, and completely
// reproducible in tests when you pass the same seed. Never use it for
// passwords, tokens, or cryptography!
fn next_state(state: u64) -> u64 {
    state
        .wrapping_mul(LCG_MULTIPLIER)
        .wrapping_add(LCG_INCREMENT)
}

// Advances the generator and maps the high bits into a factor from `2` to `12`
// (skipping trivial 0x and 1x questions). Returns `(new_state, factor)`.
fn next_factor(state: u64) -> (u64, u32) {
    let updated = next_state(state);
    // The upper bits of an LCG have much better randomness than the low bits.
    let shifted = updated >> 33;
    let factor = (shifted % 11) as u32 + 2;
    (updated, factor)
}

// Builds a fixed-size array of `QUESTION_COUNT` multiplication pairs `(a, b)`
// from `seed`. Same seed -> exact same quiz every time.
fn build_questions(seed: u64) -> [(u32, u32); QUESTION_COUNT] {
    let mut state = seed;
    let mut questions: [(u32, u32); QUESTION_COUNT] = [(0, 0); QUESTION_COUNT];
    let mut idx: usize = 0;

    while idx < QUESTION_COUNT {
        let (after_a, a) = next_factor(state);
        let (after_b, b) = next_factor(after_a);
        state = after_b;
        questions[idx] = (a, b);
        idx += 1;
    }

    questions
}

// --- Part 2: Reading the Seed and Quiz Answers ---
//
// Reusing the Lesson 6 pattern (`&mut impl BufRead`, `&mut impl Write`), we
// return a tuple `(got_value, value)` so EOF stops the session cleanly without
// needing `Option` (which Lesson 22 introduces).
fn read_seed(reader: &mut impl BufRead, out: &mut impl Write) -> (bool, u64) {
    let mut line = String::new();

    loop {
        let _ = write!(
            out,
            "Enter a seed number (or press Enter for {DEFAULT_SEED}): "
        );
        let _ = out.flush();

        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                let _ = writeln!(out, "\nEnd of input reached; exiting.");
                return (false, 0);
            }
            Ok(_) => {}
            Err(_) => {
                let _ = writeln!(out, "\nCould not read input; exiting.");
                return (false, 0);
            }
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            return (true, DEFAULT_SEED);
        }

        match trimmed.parse::<u64>() {
            Ok(seed) => return (true, seed),
            Err(_) => {
                let _ = writeln!(
                    out,
                    "'{trimmed}' is not a valid non-negative integer. Please try again."
                );
            }
        }
    }
}

fn read_answer(reader: &mut impl BufRead, out: &mut impl Write, prompt: &str) -> (bool, u32) {
    let mut line = String::new();

    loop {
        let _ = write!(out, "{prompt}");
        let _ = out.flush();

        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                let _ = writeln!(out, "\nEnd of input reached; quiz stopped early.");
                return (false, 0);
            }
            Ok(_) => {}
            Err(_) => {
                let _ = writeln!(out, "\nCould not read input; quiz stopped early.");
                return (false, 0);
            }
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            let _ = writeln!(out, "Please type a whole number.");
            continue;
        }

        match trimmed.parse::<u32>() {
            Ok(answer) => return (true, answer),
            Err(_) => {
                let _ = writeln!(out, "'{trimmed}' is not a whole number. Please try again.");
            }
        }
    }
}

// --- Part 3: Scoring and Formatting the Summary ---

fn format_scoreboard(results: [bool; QUESTION_COUNT], answered: usize) -> String {
    let mut board = String::from("[");
    let mut idx: usize = 0;

    while idx < QUESTION_COUNT {
        if idx > 0 {
            board.push(' ');
        }
        let symbol = if idx >= answered {
            '-'
        } else if results[idx] {
            'O'
        } else {
            'X'
        };
        board.push(symbol);
        idx += 1;
    }

    board.push(']');
    board
}

fn rating_message(correct: usize, answered: usize) -> String {
    const RATINGS: [&str; 4] = [
        "Keep practicing -- you will get faster every round!",
        "Good start -- review the ones you missed and try again.",
        "Strong work -- almost flawless!",
        "Perfect score!",
    ];

    if answered == 0 {
        return String::from("No questions answered.");
    }

    let index = if correct == answered {
        3
    } else if correct * 4 >= answered * 3 {
        2
    } else if correct * 2 >= answered {
        1
    } else {
        0
    };

    String::from(RATINGS[index])
}

// Runs the complete quiz for a given `seed` and returns `(correct, answered)`.
fn run_quiz(seed: u64, reader: &mut impl BufRead, out: &mut impl Write) -> (usize, usize) {
    let questions = build_questions(seed);
    let mut results: [bool; QUESTION_COUNT] = [false; QUESTION_COUNT];
    let mut correct: usize = 0;
    let mut answered: usize = 0;

    let _ = writeln!(
        out,
        "\nStarting {QUESTION_COUNT}-question times-table quiz (seed {seed})!"
    );

    for (a, b) in questions {
        let number = answered + 1;
        let prompt = format!("Question {number}/{QUESTION_COUNT}: {a} x {b} = ");
        let (got_answer, guess) = read_answer(reader, out, &prompt);
        if !got_answer {
            break;
        }

        let expected = a * b;
        if guess == expected {
            let _ = writeln!(out, "Correct!");
            results[answered] = true;
            correct += 1;
        } else {
            let _ = writeln!(out, "Not quite -- {a} x {b} = {expected}.");
        }
        answered += 1;
    }

    let board = format_scoreboard(results, answered);
    let rating = rating_message(correct, answered);
    let _ = writeln!(out, "\nScore: {correct} / {answered} {board}");
    let _ = writeln!(out, "{rating}");

    (correct, answered)
}

fn run_session(reader: &mut impl BufRead, out: &mut impl Write) {
    let _ = writeln!(out, "=== Times-Table Quiz ===");
    let (got_seed, seed) = read_seed(reader, out);
    if !got_seed {
        return;
    }
    let _ = run_quiz(seed, reader, out);
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();

    run_session(&mut reader, &mut writer);
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - A small deterministic PRNG (an LCG built with `wrapping_mul` and
//   `wrapping_add`) makes game logic reproducible in tests when driven by a
//   `seed` parameter.
// - Wrapping arithmetic prevents debug-mode overflow panics when wrap-around
//   behavior is part of the algorithm.
// - Separating `build_questions`, `read_seed`, `read_answer`, `run_quiz`, and
//   `rating_message` keeps `main` tiny and every rule easy to unit-test.
// - Reusing `&mut impl BufRead` and `&mut impl Write` lets tests and CI run
//   cases drive the full interactive quiz deterministically on every OS.

// Automated tests (`cargo test -p l09-times-table-quiz`): `#[test]` marks each
// test function, `assert_eq!` checks equality, and `Vec::new()` is an in-memory
// byte buffer (Lesson 24) used here to capture printed output in tests.
#[cfg(test)]
mod tests {
    use super::{
        QUESTION_COUNT, build_questions, format_scoreboard, next_factor, rating_message, run_quiz,
        run_session,
    };

    #[test]
    fn generator_is_deterministic_and_within_range() {
        let first = build_questions(42);
        let second = build_questions(42);
        assert_eq!(first, second);

        let different = build_questions(7);
        assert_ne!(first, different);

        let mut state = 12345_u64;
        for _ in 0..200 {
            let (updated, factor) = next_factor(state);
            state = updated;
            assert!((2..=12).contains(&factor));
        }
    }

    #[test]
    fn perfect_quiz_run_scores_full_marks() {
        let questions = build_questions(42);
        let mut input = String::new();
        for (a, b) in questions {
            let product = a * b;
            input.push_str(&format!("{product}\n"));
        }

        let mut reader = input.as_bytes();
        let mut out = Vec::new();
        let (correct, answered) = run_quiz(42, &mut reader, &mut out);
        let text = String::from_utf8(out).expect("quiz output is valid UTF-8");

        assert_eq!(correct, QUESTION_COUNT);
        assert_eq!(answered, QUESTION_COUNT);
        assert!(text.contains("Score: 5 / 5 [O O O O O]"));
        assert!(text.contains("Perfect score!"));
    }

    #[test]
    fn handles_garbage_crlf_wrong_answers_and_early_eof() {
        let questions = build_questions(42);
        let first_answer = questions[0].0 * questions[0].1;
        let wrong_second = questions[1].0 * questions[1].1 + 1;
        let input = format!("bad\r\n42\r\n\r\nhello\r\n{first_answer}\r\n{wrong_second}\r\n");

        let mut reader = input.as_bytes();
        let mut out = Vec::new();
        run_session(&mut reader, &mut out);
        let text = String::from_utf8(out).expect("quiz output is valid UTF-8");

        assert!(text.contains("'bad' is not a valid non-negative integer."));
        assert!(text.contains("Please type a whole number."));
        assert!(text.contains("'hello' is not a whole number."));
        assert!(text.contains("Correct!"));
        assert!(text.contains("Not quite --"));
        assert!(text.contains("quiz stopped early."));
        assert!(text.contains("Score: 1 / 2 [O X - - -]"));
    }

    #[test]
    fn immediate_eof_exits_cleanly() {
        let mut reader = "".as_bytes();
        let mut out = Vec::new();
        run_session(&mut reader, &mut out);
        let text = String::from_utf8(out).expect("quiz output is valid UTF-8");

        assert!(text.contains("End of input reached; exiting."));
    }

    #[test]
    fn scoreboard_and_ratings_cover_all_bands() {
        assert_eq!(
            format_scoreboard([true, false, true, false, false], 3),
            "[O X O - -]"
        );
        assert_eq!(rating_message(0, 0), "No questions answered.");
        assert_eq!(rating_message(5, 5), "Perfect score!");
        assert!(rating_message(4, 5).contains("Strong work"));
        assert!(rating_message(3, 5).contains("Good start"));
        assert!(rating_message(1, 5).contains("Keep practicing"));
    }
}
