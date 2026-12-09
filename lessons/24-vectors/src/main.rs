//! # Lesson 24: Vectors
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Growable heap lists with `Vec<T>`, pushing and popping, indexing versus
//! panic-free `.get()`, iterating by shared reference, mutable reference, and
//! by value, sorting in place, and why pushing while borrowed fails with
//! `E0502`.
//!
//! Run it with: `cargo run -p l24-vectors`

// --- LESSON START ---

// --- Part 1: Growing Lists With `Vec<T>` ---
//
// Arrays (`[i32; 4]`, Lesson 8) have a fixed length known at compile time.
// When the number of elements can grow or shrink while the program runs, use a
// VECTOR (`Vec<T>`, automatically in scope from the prelude).
//
// Just like `String` (Lesson 10), a `Vec<T>` stores a three-word header on the
// stack `(ptr, len, capacity)` pointing to a contiguous buffer of `T` elements
// on the heap.
//
// Create an empty vector with `Vec::new()` and add elements dynamically with
// `.push()`, or create one with known initial values using the `vec![...]`
// macro.
fn keep_positive(raw: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for &value in raw {
        if value > 0 {
            out.push(value);
        }
    }
    out
}

// A function that only reads elements should take a slice `&[i32]` rather than
// `&Vec<i32>`, because `&Vec<i32>` automatically coerces to `&[i32]` -- and
// fixed-size arrays work too!
fn sum_by_ref(values: &[i32]) -> i32 {
    let mut total = 0;
    // Iterating over `&[i32]` borrows each element without moving the vector.
    for value in values {
        total += *value;
    }
    total
}

// --- Part 2: Indexing vs `.get()` ---
//
// Just like arrays:
// - `values[index]` returns the element directly, OR PANICS if `index >= len`.
// - `values.get(index)` returns `Option<&T>`: `Some(&elem)` when in bounds and
//   `None` when out of bounds -- never panicking!
fn safe_at(values: &[i32], index: usize) -> Option<i32> {
    values.get(index).copied()
}

// --- Part 3: Iterating Mutably and Sorting ---
//
// `for value in &mut vec` borrows each element as `&mut T`, letting you update
// elements in place with `*value += ...`.
// `vec.sort()` sorts elements in ascending order in place.
fn add_offset_and_sort(values: &mut [i32], offset: i32) {
    for value in values.iter_mut() {
        *value += offset;
    }
    values.sort();
}

// --- Part 4: Iterating by Value (Consuming a `Vec`) ---
//
// `for item in vec` (without `&`) MOVES ownership of `vec` and every element
// inside it into the loop. That is handy when transforming a `Vec<String>`
// without cloning each `String`, and `vec` cannot be used after the loop.
fn join_owned_labels(labels: Vec<String>, sep: &str) -> String {
    let mut out = String::new();
    let mut first = true;
    for label in labels {
        if !first {
            out.push_str(sep);
        }
        out.push_str(&label);
        first = false;
    }
    out
}

fn main() {
    // 1. Build a vector dynamically with `Vec::new()` and `.push()`.
    let mut readings = keep_positive(&[42, -5, 18, 35, 29]);
    println!("Initial readings: {readings:?}");

    // 2. Prefer `.get(i)` over `[i]` whenever an index might be out of bounds.
    println!("Index 1 via get: {:?}", safe_at(&readings, 1));
    println!("Index 9 via get: {:?}", safe_at(&readings, 9));

    // 3. Iterate by shared reference -- `readings` remains owned and usable.
    let sum = sum_by_ref(&readings);
    println!("Sum by reference: {sum} (len still {})", readings.len());

    // 4. Why can't you push while holding a reference into the vector (`E0502`)?
    //    If `.push()` exceeds `capacity`, `Vec` allocates a bigger heap buffer
    //    and frees the old one, which would leave an existing `&readings[0]`
    //    dangling! Dropping/finishing borrows before `.push()` keeps memory safe.

    // 5. Mutate in place, sort ascending, and pop the largest element off the end.
    add_offset_and_sort(&mut readings, 5);
    println!("After +5 and sort: {readings:?}");

    let highest = readings.pop();
    println!("Popped highest: {highest:?}");

    // 6. Create with `vec![...]` and consume by value in a `for` loop.
    let labels = vec![
        String::from("alpha"),
        String::from("beta"),
        String::from("gamma"),
    ];
    let joined = join_owned_labels(labels, " | ");
    println!("Consumed labels: {joined}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `Vec<T>` is a growable, heap-allocated list; build one with `Vec::new()` +
//   `.push()` or the `vec![...]` macro, and remove from the end with `.pop()`.
// - Use `.get(index)` (which returns `Option<&T>`) instead of `v[index]` when
//   an index might be out of bounds, so your program never panics.
// - Holding a reference to a vector element while pushing fails with `E0502`,
//   because reallocation could move the elements and leave the reference dangling.
// - `for x in &v` borrows elements, `for x in &mut v` mutates them in place,
//   and `for x in v` consumes the vector and moves each element out.
// - `v.sort()` sorts a vector in ascending order in place.

// Automated tests (`cargo test -p l24-vectors`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{add_offset_and_sort, join_owned_labels, keep_positive, safe_at, sum_by_ref};

    #[test]
    fn keep_positive_pushes_only_positive_values() {
        assert_eq!(keep_positive(&[-3, 0, 7, -1, 12]), vec![7, 12]);
        assert_eq!(keep_positive(&[-1, -2]), Vec::<i32>::new());
    }

    #[test]
    fn safe_at_returns_some_in_bounds_and_none_out_of_bounds() {
        let nums = vec![10, 20, 30];
        assert_eq!(safe_at(&nums, 0), Some(10));
        assert_eq!(safe_at(&nums, 2), Some(30));
        assert_eq!(safe_at(&nums, 3), None);
        assert_eq!(safe_at(&[], 0), None);
    }

    #[test]
    fn sum_and_mutate_sort_work_on_vectors() {
        let mut nums = vec![9, -2, 4, 1];
        assert_eq!(sum_by_ref(&nums), 12);

        add_offset_and_sort(&mut nums, 3);
        assert_eq!(nums, vec![1, 4, 7, 12]);
        assert_eq!(nums.pop(), Some(12));
        assert_eq!(nums.len(), 3);
    }

    #[test]
    fn join_owned_labels_consumes_vec_and_handles_empty() {
        let labels = vec![String::from("one"), String::from("two")];
        assert_eq!(join_owned_labels(labels, ", "), "one, two");
        assert_eq!(join_owned_labels(Vec::new(), ", "), "");
    }
}
