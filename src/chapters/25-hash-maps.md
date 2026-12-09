# Lesson 25: Hash Maps

> **What you'll learn:** storing key-value pairs in `HashMap<K, V>`, inserting and reading entries safely, updating or initializing values with the entry API, counting words, and understanding how hash maps take ownership of keys and values.
>
> **Before you start:** [Lesson 22: `Option`](22-option.md) and [Lesson 24: Vectors](24-vectors.md).

When you want to look up a value by a name or key rather than by numeric
position, use a **hash map**: `std::collections::HashMap<K, V>`. Unlike `Vec`,
`HashMap` is not in the prelude, so bring it into scope with
`use std::collections::HashMap;`. (If you came from the C course, compare this
with [Lesson 28 of C From The Ground Up](https://cfromthegroundup.com/lessons/28-hash-table):
there you implemented buckets, hashing, and resizing by hand; in Rust,
`HashMap` handles hashing, resizing, and memory cleanup automatically.)

## Inserting, Looking Up, and Ownership

- `map.insert(key, value)` inserts the pair and returns `Option<V>`: `None` for
  a brand-new key, or `Some(old_value)` when overwriting an existing key.
- `map.get(key)` borrows the value as `Option<&V>` without panicking on missing
  keys. On a `HashMap<String, V>`, you can query directly with a `&str` such as
  `stock.get("apples")`.
- **Ownership:** `Copy` keys/values (like `u32`) are copied into the map, while
  owned heap types (like `String`) are **moved** into the map, making the
  original variable unusable afterward (`E0382`).

## The Entry API and Counting Words

The **entry API** (`map.entry(key).or_insert(default)`) inserts `default` only
if `key` is absent and returns a `&mut V` pointing to the value inside the map.
That makes word counting concise and avoids doing two lookups:

```rust,noplayground
for raw_word in text.split_whitespace() {
    let word = raw_word.to_ascii_lowercase();
    let count = counts.entry(word).or_insert(0);
    *count += 1;
}
```

`HashMap` deliberately randomizes its iteration order on every run to protect
against hash-collision attacks. Whenever you need deterministic output (for
printing or testing), collect the entries into a `Vec` and call `.sort()`.

## Full Source

```rust,noplayground
{{#include ../../lessons/25-hash-maps/src/main.rs}}
```

## Run It

```sh
cargo run -p l25-hash-maps
```

You should see:

```text
Lookup 'apples': Some(12)
Lookup 'pears': None
Replaced old 'apples' count: Some(12)
After or_insert -> apples: 20, bananas: 7
Word counts (sorted):
  fast: 1
  rust: 3
  safe: 2
```

Run the lesson's tests with:

```sh
cargo test -p l25-hash-maps
```

## Check Yourself

<!-- course:quiz 25-hash-maps -->

## Try It Yourself

### Exercise 1: Word Counter With the Entry API

Implement two functions:
- `count_words(text: &str) -> HashMap<String, usize>`: split `text` on
  whitespace, lowercase each word with `to_ascii_lowercase()`, and count
  occurrences using `.entry(...).or_insert(0)`.
- `lookup_count(counts: &HashMap<String, usize>, word: &str) -> usize`:
  return the stored count for `word.to_ascii_lowercase()`, or `0` if absent.

<!-- course:exercise 25-hash-maps/1-word-counter -->

### Exercise 2: Inventory Stock Tracking

Implement two functions operating on a `HashMap<String, u32>`:
- `restock(stock: &mut HashMap<String, u32>, item: &str, amount: u32)`:
  add `amount` to `item`'s count (inserting it starting at `0` if absent).
- `take_item(stock: &mut HashMap<String, u32>, item: &str, amount: u32) -> Result<u32, String>`:
  look up `item` with `.get_mut(item)`. Return `Err` if `item` is missing
  or its current count is less than `amount`; otherwise subtract `amount`
  and return `Ok(remaining)`.

<!-- course:exercise 25-hash-maps/2-inventory-updates -->

### Exercise 3: Insert-If-Absent and Sorted Keys

Implement two functions:
- `insert_if_absent(scores: &mut HashMap<String, i32>, name: String, default_score: i32) -> i32`:
  use `.entry(name).or_insert(default_score)` so existing scores are never
  overwritten, and return the resulting score for that key.
- `sorted_keys(scores: &HashMap<String, i32>) -> Vec<String>`: return all
  keys from `scores` in ascending alphabetical order.

<!-- course:exercise 25-hash-maps/3-defaults-and-sorted-keys -->
