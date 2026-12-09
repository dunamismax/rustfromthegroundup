# Lesson 36: Smart Pointers

> **What you'll learn:** storing recursive types on the heap with `Box<T>`, single-threaded shared ownership with `Rc<T>`, interior mutability and runtime borrow checking with `RefCell<T>`, breaking reference cycles with `Weak<T>`, and why unboxed recursive types fail with `E0072`.
>
> **Before you start:** [Lesson 10: Stack and Heap](10-stack-and-heap.md), [Lesson 17: `Drop` and Cleanup](17-drop-and-cleanup.md), and [Lesson 21: Enums and `match`](21-enums-and-match.md).

A **smart pointer** is a type that wraps a heap pointer together with extra
metadata or ownership rules (`String` and `Vec<T>` are already smart pointers).
In this lesson you meet the four core standard-library smart pointers for
single-threaded programs: `Box<T>`, `Rc<T>`, `RefCell<T>`, and `Weak<T>`.

## `Box<T>` and Recursive Types

`Box<T>` owns a single heap-allocated value and frees it automatically when the
`Box` goes out of scope. Its main uses are trait objects
([Lesson 31](31-trait-objects.md)) and **recursive types** such as linked lists
and syntax trees:

```text
Stack           Heap
+------+        +------+------+       +------+------+       +-------+
| head |------->|  10  | next |------>|  20  | next |------>| Empty |
+------+        +------+------+       +------+------+       +-------+
```

(If you came from the C course, compare this with
[Lesson 20 of C From The Ground Up](https://cfromthegroundup.com/lessons/20-linked-lists):
in C, every linked-list node had to be allocated with `malloc` and walked with
manual `free` calls; in Rust, `Box<IntList>` allocates on the heap and drops
every node automatically when the list leaves scope.)

## Shared Ownership (`Rc<T>`), Interior Mutability (`RefCell<T>`), and `Weak<T>`

| Type | Ownership / Mutability | Checked when? | Typical use |
| --- | --- | --- | --- |
| `Box<T>` | Single owner; mutable if `mut` | Compile time | Recursive types, `Box<dyn Trait>` |
| `Rc<T>` | Multiple owners (**reference counting**), read-only | Compile time + count at drop | Shared read-only data in one thread |
| `RefCell<T>` | Single owner; **interior mutability** through `&RefCell<T>` | Runtime (`borrow` / `borrow_mut` / `try_borrow_mut`) | Mutating behind `&self` or inside `Rc<RefCell<T>>` |
| `Weak<T>` | Non-owning **weak reference** (`Rc::downgrade` / `.upgrade()`) | Runtime (`Option<Rc<T>>`) | Back-pointers (child -> parent) that break reference cycles |

Write `Rc::clone(&shared)` rather than `shared.clone()` so readers see at a
glance that it only increments a reference count rather than deep-copying data.
Note that `Rc` and `RefCell` are single-threaded; Part 6 introduces their
thread-safe counterparts `Arc` and `Mutex`.

## When the compiler says no

Defining a recursive enum without `Box` gives the type infinite stack size:

```rust,noplayground
{{#include ../../lessons/36-smart-pointers/compile_fail/E0072-recursive-type-infinite-size.rs}}
```

The compiler rejects this with error code
[`E0072`](https://doc.rust-lang.org/error_codes/E0072.html):

```text
{{#include ../../lessons/36-smart-pointers/compile_fail/E0072-recursive-type-infinite-size.txt}}
```

Wrap the recursive `List` field in `Box<List>`: a `Box` is always a single
pointer word on the stack, so the compiler can compute a finite size for `List`.

## Full Source

```rust,noplayground
{{#include ../../lessons/36-smart-pointers/src/main.rs}}
```

## Run It

```sh
cargo run -p l36-smart-pointers
```

You should see:

```text
Boxed list: [10, 20, 30] (len 3)
Rc strong counts: start=1, shared=3, after drop=1
Rc<RefCell> shared log: ["worker-a: started", "worker-b: finished"]
try_borrow_mut while borrowed: Err (avoided panic)
Weak parent upgrade: alive=Some("root"), after parent drop=None
```

Run the lesson's tests with:

```sh
cargo test -p l36-smart-pointers
```

## Check Yourself

<!-- course:quiz 36-smart-pointers -->

## Try It Yourself

### Exercise 1: A Boxed Linked List

Complete the methods on the recursive `List` enum:
- `push_front(self, value: i32) -> Self`: prepend `value` onto the front of
  the list using `Box::new(self)`.
- `sum(&self) -> i32`: return the sum of all integers stored in the list
  (`0` for `List::Nil`).
- `to_vec(&self) -> Vec<i32>`: collect all values in order into a `Vec<i32>`.

<!-- course:exercise 36-smart-pointers/1-boxed-linked-list -->

### Exercise 2: Shared Mutable Log With `Rc<RefCell<Vec<String>>>`

Complete `SharedLog` so multiple handles share and append to the same log:
- `SharedLog::empty() -> Self`: create an empty shared log.
- `share(&self) -> Self`: return another handle pointing to the same log
  using `Rc::clone`.
- `push(&self, entry: &str)`: append `String::from(entry)` using
  `borrow_mut()`.
- `snapshot(&self) -> Vec<String>`: return a cloned copy of all entries.
- `owner_count(&self) -> usize`: return `Rc::strong_count(&self.entries)`.

<!-- course:exercise 36-smart-pointers/2-rc-refcell-shared-log -->

### Exercise 3: Fix a Recursive Enum With `Box` (`E0072`)

This starter fails to compile with error `E0072` because `ExprNode::Neg`
embeds another `ExprNode` directly by value, giving the enum infinite size.
Run `cargo check -p x36-3-e0072-fix-recursive-enum`, read the error, and
wrap the recursive `ExprNode` in `Box<ExprNode>` (and `Box::new(...)` in
`negate`) so the package compiles cleanly.

<!-- course:exercise 36-smart-pointers/3-e0072-fix-recursive-enum -->
