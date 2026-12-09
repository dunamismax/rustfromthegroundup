# Lesson 18: Text Statistics (Part 2 Project)

> **What you'll learn:** combining ownership, shared borrows (`&str`), mutable array borrows (`&mut [usize; 26]`), slices, explicit lifetimes (`'a`), and deterministic `Drop` to build a zero-clone text statistics tool.
>
> **Before you start:** [Lessons 10-17](17-drop-and-cleanup.md) (all of Part 2: Ownership) and [Lesson 6: Reading Input](06-reading-input.md).

This project closes **Part 2: Ownership** by putting every concept from
Lessons 10 through 17 to work in one real command-line tool. It reads arbitrary
text from standard input until EOF and reports:

- total bytes and Unicode characters (`char`),
- line count and word count,
- the longest word (with leading and trailing punctuation stripped), and
- the most common ASCII letter (case-insensitive, alphabetical tie-break).

## One Heap Buffer, Zero Clones

The entire program allocates **one** owned `String` (`text`) for the input and
performs every calculation with borrows, slices, and a fixed-size stack array
-- with zero `.clone()` calls (enforced in the test suite by Clippy's
`redundant_clone` lint):

```text
STACK (main frame)                    HEAP (single String buffer)
+---------------------+               +----------------------------------+
| text: String        |               | "Rust owns memory cleanly.\n..." |
|   ptr --------------+-------------->|        ^        ^                |
|   len, cap          |               +--------|--------|----------------+
+---------------------+                        |        |
| best: &str          |                        |        |
|   ptr --------------+------------------------+        |
|   len = 9           |   (zero-copy slice inside `text`!)
+---------------------+
| counts: [usize; 26] |   (26 letter counters directly on the stack!)
+---------------------+
```

Notice how each Part 2 lesson fits together:

- **Stack and heap (Lesson 10):** `text` holds all input bytes in one heap
  buffer, while `counts: [usize; 26]` lives on the stack with zero heap
  allocation.
- **Borrowing (Lesson 12):** `count_lines`, `count_words`, `count_chars`, and
  `write_report` all borrow `&str`.
- **Mutable references (Lesson 13):** `tally_ascii_letters(text, &mut counts)`
  updates the 26-element array in place.
- **Slices (Lesson 14):** `trim_punctuation` and `longest_word` return `&str`
  sub-slices pointing straight into `text`'s bytes without allocating a single
  `String`.
- **Lifetimes (Lesson 16):** `longest_word(text: &str) -> &str` uses lifetime
  elision, while `longer_word<'a>(left: &'a str, right: &'a str) -> &'a str`
  uses explicit `'a` to choose between two borrowed slices.
- **Drop (Lesson 17):** when `main` exits, `text` drops automatically and frees
  its single heap buffer.

## Full Source

```rust,noplayground
{{#include ../../lessons/18-text-statistics/src/main.rs}}
```

## Run It

Pipe any text into the program (or type lines and press `Ctrl-D` on
macOS/Linux, or `Ctrl-Z` then `Enter` on Windows):

```sh
printf 'Rust owns memory cleanly.\nBorrowing and slices avoid extra clones!\n' | cargo run -p l18-text-statistics
```

You should see:

```text
=== Text Statistics ===
Bytes: 67
Characters: 67
Lines: 2
Words: 10
Longest word: 'Borrowing' (9 chars)
Most common letter: 'o' (6)
```

Run the lesson's tests with:

```sh
cargo test -p l18-text-statistics
```

## Check Yourself

<!-- course:quiz 18-text-statistics -->

## Try It Yourself

### Exercise 1: Lines and Longest Word Using Slices Only

Implement two read-only analysis functions that allocate nothing:
- `count_lines(text: &str) -> usize`: count the number of lines in `text`
  (`0` if `text` is empty).
- `longest_word(text: &str) -> &str`: split `text` on whitespace, strip
  leading and trailing non-alphanumeric punctuation from each word, and
  return the longest resulting `&str` slice (by character count, keeping
  the first word on a tie, or `""` if there are no alphanumeric words).

<!-- course:exercise 18-text-statistics/1-word-slice-stats -->

### Exercise 2: Letter Frequency Using Mutable Array Borrows

Implement two zero-allocation letter-counting functions:
- `tally_ascii_letters(text: &str, counts: &mut [usize; 26])`: increment
  `counts[0]` for `'a'`/`'A'` through `counts[25]` for `'z'`/`'Z'`,
  ignoring non-ASCII-letter bytes.
- `most_common_letter(counts: &[usize; 26]) -> (char, usize)`: return the
  lowercase letter and count with the highest frequency (breaking ties
  alphabetically), or `(' ', 0)` if every count is `0`.

<!-- course:exercise 18-text-statistics/2-letter-frequency -->

### Exercise 3: Case-Insensitive Word Match and Lifetime Selection Without Cloning

Implement two borrow-only helpers with zero `.clone()` calls:
- `count_matching_words(text: &str, target: &str) -> usize`: count how many
  whitespace-separated words in `text` (after stripping leading and
  trailing non-alphanumeric punctuation) match `target` using
  `eq_ignore_ascii_case`.
- `longer_trimmed<'a>(a: &'a str, b: &'a str) -> &'a str`: trim both `a`
  and `b`, and return whichever trimmed slice has more bytes (returning the
  trimmed `a` on a tie).

<!-- course:exercise 18-text-statistics/3-zero-clone-summary -->
