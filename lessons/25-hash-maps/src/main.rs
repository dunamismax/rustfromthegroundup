//! # Lesson 25: Hash Maps
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Storing key-value pairs with `HashMap<K, V>`, inserting and looking up
//! entries safely, updating or initializing values with the entry API,
//! counting words, and understanding how hash maps take ownership of keys and
//! values.
//!
//! Run it with: `cargo run -p l25-hash-maps`

// Unlike `Vec`, `Option`, and `Result`, `HashMap` is not in the prelude, so we
// bring it into scope from `std::collections` (Lesson 27 covers `use` in full).
use std::collections::HashMap;

// --- LESSON START ---

// --- Part 1: Creating and Updating a `HashMap` ---
//
// A HASH MAP (`HashMap<K, V>`) stores key-value pairs on the heap so you can
// look up a value by its key directly instead of scanning a whole vector.
//
// Ownership rules apply to keys and values:
// - `Copy` types (like `u32` or `i32`) are copied into the map.
// - Owned types (like `String`) are MOVED into the map: the `HashMap` becomes
//   the new owner, so the original variable cannot be used afterward (`E0382`).
//
// `.insert(key, value)` inserts the pair and returns `Option<V>`:
// - `None` if `key` was not in the map before;
// - `Some(old_value)` if `key` already existed (and was overwritten).
//
// `.get(key)` borrows the stored value as `Option<&V>` without panicking on
// missing keys. For a `HashMap<String, V>`, you can look up with `&str`
// directly (like `stock.get("apples")`).

// --- Part 2: The Entry API and Counting Words ---
//
// Often you want to "insert a default if this key is missing, then update the
// value." The ENTRY API (`map.entry(key).or_insert(default)`) does that in one
// lookup and returns `&mut V` pointing to the value inside the map!
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw_word in text.split_whitespace() {
        let word = raw_word.to_ascii_lowercase();
        let count = counts.entry(word).or_insert(0);
        *count += 1;
    }
    counts
}

// `HashMap` randomizes its iteration order on every run to protect against
// hash-collision attacks. Whenever you want deterministic, sorted output,
// collect the entries into a `Vec` and sort it (Lesson 24).
fn sorted_word_counts(counts: &HashMap<String, usize>) -> Vec<(String, usize)> {
    let mut pairs = Vec::new();
    for (word, &count) in counts {
        pairs.push((word.clone(), count));
    }
    pairs.sort();
    pairs
}

fn main() {
    // 1. Insert key-value pairs. `item_key` moves into `stock`.
    let mut stock: HashMap<String, u32> = HashMap::new();
    let item_key = String::from("apples");
    stock.insert(item_key, 12);
    // `item_key` has been moved into `stock` and cannot be printed now.

    println!("Lookup 'apples': {:?}", stock.get("apples"));
    println!("Lookup 'pears': {:?}", stock.get("pears"));

    // 2. Inserting an existing key overwrites it and returns `Some(old_value)`.
    let previous = stock.insert(String::from("apples"), 20);
    println!("Replaced old 'apples' count: {previous:?}");

    // 3. The entry API inserts only when the key is absent:
    //    "apples" already has 20 (unchanged); "bananas" is missing (set to 7).
    stock.entry(String::from("apples")).or_insert(99);
    stock.entry(String::from("bananas")).or_insert(7);
    println!(
        "After or_insert -> apples: {}, bananas: {}",
        stock.get("apples").copied().unwrap_or(0),
        stock.get("bananas").copied().unwrap_or(0)
    );

    // 4. Count words with `.entry(word).or_insert(0)` and print in sorted order.
    let counts = count_words("Rust safe fast rust SAFE rust");
    println!("Word counts (sorted):");
    for (word, count) in sorted_word_counts(&counts) {
        println!("  {word}: {count}");
    }
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `HashMap<K, V>` (from `std::collections::HashMap`) maps keys to values on
//   the heap; `.get(key)` returns `Option<&V>` without panicking.
// - Inserting a non-`Copy` key or value (like `String`) moves ownership into
//   the map.
// - `.insert(k, v)` overwrites an existing key and returns `Some(old_value)`;
//   `.entry(k).or_insert(default)` inserts only if absent and returns `&mut V`.
// - `HashMap` iteration order is deliberately randomized; sort keys into a
//   `Vec` whenever you need deterministic output.

// Automated tests (`cargo test -p l25-hash-maps`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{count_words, sorted_word_counts};

    #[test]
    fn counts_words_case_insensitively() {
        let counts = count_words("Go rust RUST go");
        assert_eq!(counts.get("go"), Some(&2));
        assert_eq!(counts.get("rust"), Some(&2));
        assert_eq!(counts.get("missing"), None);
    }

    #[test]
    fn empty_input_produces_empty_map() {
        let counts = count_words("   \n\t  ");
        assert!(counts.is_empty());
        assert!(sorted_word_counts(&counts).is_empty());
    }

    #[test]
    fn sorted_word_counts_is_deterministic() {
        let counts = count_words("pear apple pear");
        assert_eq!(
            sorted_word_counts(&counts),
            vec![(String::from("apple"), 1), (String::from("pear"), 2)]
        );
    }
}
