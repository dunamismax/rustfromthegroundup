//! # Exercise 3: Fix Use After Move (`E0382`)
//!
//! This starter fails to compile with error `E0382` because `base` is moved
//! into `finish_label(base)` and then read again on the next line. Run
//! `cargo check -p x11-3-e0382-fix-use-after-move`, read the error, and fix
//! `make_excited_and_len` by reading `base.len()` BEFORE moving `base`.

fn finish_label(mut s: String) -> String {
    s.push('!');
    s
}

pub fn make_excited_and_len(base: String) -> (String, usize) {
    // Read `base.len()` while `base` still owns the String, THEN move `base`.
    let original_len = base.len();
    let excited = finish_label(base);
    (excited, original_len)
}
