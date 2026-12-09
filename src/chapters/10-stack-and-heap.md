# Lesson 10: Stack and Heap

> **What you'll learn:** how your program uses the stack and the heap at runtime, why fixed-size values live on the stack while a `String`'s bytes live on the heap, what `String`'s 3-word stack header (`ptr`, `len`, `cap`) looks like, and how capacity and reallocation work.
>
> **Before you start:** [Lessons 1-9](09-times-table-quiz.md).

Welcome to **Part 2: Ownership**. Ownership is the idea that makes Rust unique
-- and it is much easier to understand once you have a clear picture of what
memory looks like while your program runs. (If you came from the C course,
compare this with
[Lesson 13 of C From The Ground Up](https://cfromthegroundup.com/lessons/13-dynamic-memory-allocation):
in C you allocate heap memory with `malloc` and release it by hand with `free`;
in Rust, `String` manages that heap buffer for you automatically using the
ownership rules you will learn over the next eight lessons.)

## The Stack

The **stack** is a fast, ordered region of memory (last-in, first-out). Every
function call pushes a **stack frame** holding its parameters and fixed-size
local variables (`i32`, `bool`, `char`, tuples, fixed-size arrays `[T; N]`).
When the function returns, its frame pops off in one instant step:

```text
BEFORE calling add_bonus(10):         DURING add_bonus(10):               AFTER add_bonus returns:
+---------------------------+         +---------------------------+       +---------------------------+
| main() frame              |         | add_bonus() frame         |       | main() frame              |
|   score: i32 = 10         |         |   base: i32 = 10          |       |   score: i32 = 10         |
|   ready: bool = true      |         |   bonus: i32 = 5          |       |   ready: bool = true      |
+---------------------------+         +---------------------------+       |   total: i32 = 15         |
                                      | main() frame              |       +---------------------------+
                                      |   score: i32 = 10         |       (add_bonus frame popped!)
                                      |   ready: bool = true      |
                                      +---------------------------+
```

## The Heap and `String`'s 3-Word Header

Values whose size can change at runtime -- like a `String` built from user
input -- cannot store their bytes directly on the stack. Instead, `String`
requests an **allocation** on the **heap** and keeps a fixed 3-word header on
the stack:

1. `ptr` -- a **pointer** (memory address) to the heap buffer.
2. `len` -- the number of UTF-8 bytes currently stored (`s.len()`).
3. `cap` -- the **capacity**, or how many bytes fit before reallocating
   (`s.capacity()`, always `>= s.len()`).

```text
BEFORE s.push_str(" world"):
STACK (frame)                          HEAP
+--------------------+                 +---+---+---+---+---+
| s: String          |                 | h | e | l | l | o |
|   ptr  ------------+---------------->|   |   |   |   |   |
|   len  = 5         |                 +---+---+---+---+---+
|   cap  = 5         |                   5 bytes allocated
+--------------------+

AFTER s.push_str(" world") (exceeds cap = 5 -> allocates larger buffer):
STACK (frame)                          HEAP (new buffer; old buffer freed)
+--------------------+                 +---+---+---+---+---+---+---+---+---+---+---+---+
| s: String          |                 | h | e | l | l | o |   | w | o | r | l | d |...|
|   ptr  ------------+---------------->|   |   |   |   |   |   |   |   |   |   |   |   |
|   len  = 11        |                 +---+---+---+---+---+---+---+---+---+---+---+---+
|   cap >= 11        |                   at least 11 bytes allocated
+--------------------+
```

Notice two surprising facts:
- `String::new()` has `capacity() == 0` -- it does **not** allocate on the heap
  until you push at least one byte.
- `size_of::<String>()` is *always* 3 pointer-sized words (24 bytes on 64-bit
  machines), whether the string holds 0 bytes or a million bytes.

## Preallocating with `String::with_capacity`

When you know how many bytes you are about to push, `String::with_capacity(n)`
reserves one heap buffer up front so repeated `.push_str()` calls never
reallocate:

```text
BEFORE loop (String::with_capacity(10)):
STACK                                  HEAP (10 empty slots ready)
+--------------------+                 +---+---+---+---+---+---+---+---+---+---+
| buf: String        |                 | . | . | . | . | . | . | . | . | . | . |
|   ptr  ------------+---------------->|   |   |   |   |   |   |   |   |   |   |
|   len  = 0         |                 +---+---+---+---+---+---+---+---+---+---+
|   cap >= 10        |
+--------------------+

AFTER 5 calls to buf.push_str("ha"):
STACK                                  HEAP (same buffer, no reallocation!)
+--------------------+                 +---+---+---+---+---+---+---+---+---+---+
| buf: String        |                 | h | a | h | a | h | a | h | a | h | a |
|   ptr  ------------+---------------->|   |   |   |   |   |   |   |   |   |   |
|   len  = 10        |                 +---+---+---+---+---+---+---+---+---+---+
|   cap >= 10        |
+--------------------+
```

Keep this stack-header + heap-buffer picture in mind: in Lesson 11 it explains
*why* assigning one `String` to another **moves** ownership instead of copying
the pointer.

## Full Source

```rust,noplayground
{{#include ../../lessons/10-stack-and-heap/src/main.rs}}
```

## Run It

```sh
cargo run -p l10-stack-and-heap
```

On a 64-bit machine, you should see:

```text
Stack value after add_bonus(10): 15
Empty String: len = 0, capacity = 0 (allocated? false)
String stack header size: 3 pointer-sized words (24 bytes on this machine)
Fixed-size stack types: i32 = 4 bytes, [i32; 4] = 16 bytes
Before push_str: len = 5, capacity = 5
After push_str: len = 11, capacity >= len? true
Preallocated 'ha' x 5: len = 10, reallocated? false (hahahahaha)
```

Run the lesson's tests with:

```sh
cargo test -p l10-stack-and-heap
```

## Check Yourself

<!-- course:quiz 10-stack-and-heap -->

## Try It Yourself

### Exercise 1: Measure Spare Heap Capacity

Implement `spare_capacity`: create a `String` using
`String::with_capacity(reserved)`, append `text` with `.push_str(text)`,
and return how many unused bytes remain in its heap buffer
(`buffer.capacity() - buffer.len()`).

<!-- course:exercise 10-stack-and-heap/1-capacity-headroom -->

### Exercise 2: Repeat Text Without Reallocating

Implement `repeat_without_realloc`: preallocate a `String` using
`String::with_capacity(piece.len() * times)`, record its initial capacity,
append `piece` `times` times with `.push_str(piece)`, and return
`(built_string, stayed_same_capacity)` where `stayed_same_capacity` is
`built.capacity() == initial_cap`.

<!-- course:exercise 10-stack-and-heap/2-build-without-realloc -->

### Exercise 3: Stack Sizes of Fixed Types vs `String`

Implement two functions using `std::mem::size_of::<T>()`:
- `array_of_four_i32_bytes() -> usize`: return the stack size in bytes of
  `[i32; 4]`.
- `string_header_words() -> usize`: return how many `usize`-sized words a
  `String` occupies on the stack (`size_of::<String>() / size_of::<usize>()`).

<!-- course:exercise 10-stack-and-heap/3-stack-size-check -->
