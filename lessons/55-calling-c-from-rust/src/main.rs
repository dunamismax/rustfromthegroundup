//! # Lesson 55: Calling C from Rust
//!
//! Part 7: Under the Hood. First published 2026-12-09.
//!
//! Calls C functions from Rust using `unsafe extern "C"`, compiles a C source
//! file portably with a `build.rs` build script and the `cc` crate, converts
//! strings safely with `CString` and `CStr`, and manages C-allocated memory
//! cleanly with an RAII `Drop` guard so C always frees what C allocated.
//!
//! Run it with: `cargo run -p l55-calling-c-from-rust`

use std::ffi::{CStr, CString, c_char};
use std::ptr;

// --- LESSON START ---

// Talking to code written in another language is called FFI (Foreign Function
// Interface). C is the universal lingua franca of systems programming, and
// Rust can call C libraries with zero runtime overhead using the C ABI
// (Application Binary Interface -- the low-level rules for how arguments,
// return values, and struct fields are passed in registers and memory).
//
// In `build.rs` (a Cargo BUILD SCRIPT that runs before your crate compiles),
// we used the `cc` crate (https://docs.rs/cc) to compile `c_src/stats.c` into
// a static archive `c_stats` on Linux, macOS, and Windows (MSVC) alike.
//
// Structs shared across C and Rust must be marked `#[repr(C)]` (C
// REPRESENTATION) so `rustc` lays out their fields in the exact declaration
// order and alignment a C compiler expects instead of reordering them.

#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq)]
struct StatsSummary {
    count: usize,
    sum: i64,
}

// In Rust 2024 edition, foreign blocks are written `unsafe extern "C" { ... }`
// because the Rust compiler cannot inspect the C file to check that these
// signatures actually match `c_src/stats.h`. Getting a signature wrong causes
// undefined behavior at runtime!
unsafe extern "C" {
    fn c_weighted_sum(values: *const i32, len: usize) -> i64;
    fn c_summarize(values: *const i32, len: usize, out: *mut StatsSummary);
    fn c_count_char(text: *const c_char, target: u8) -> usize;
    fn c_repeat_greeting(name: *const c_char, times: usize) -> *mut c_char;
    fn c_free_string(ptr: *mut c_char);
}

// --- Safe Rust wrappers around the C functions ---

/// Safe wrapper around `c_weighted_sum`: passes a slice's pointer and length.
fn weighted_sum(values: &[i32]) -> i64 {
    // SAFETY: `values.as_ptr()` is valid for reads of `values.len()` contiguous
    // `i32` elements (and `c_weighted_sum` returns 0 immediately when `len == 0`
    // without dereferencing the pointer).
    unsafe { c_weighted_sum(values.as_ptr(), values.len()) }
}

/// Safe wrapper around `c_summarize`: passes a mutable `#[repr(C)]` out-pointer.
fn summarize(values: &[i32]) -> StatsSummary {
    let mut out = StatsSummary::default();
    // SAFETY: `values.as_ptr()` is valid for `values.len()` reads, `&raw mut out`
    // points to a live, aligned, initialized `StatsSummary` whose `#[repr(C)]`
    // layout matches `c_src/stats.h`, and `c_summarize` does not retain either
    // pointer after returning.
    unsafe {
        c_summarize(values.as_ptr(), values.len(), &raw mut out);
    }
    out
}

/// Converts a Rust `&str` to an owned `CString` for C APIs.
///
/// Rust strings store an explicit byte length and may contain `\0` bytes
/// anywhere. C strings end at the first NUL TERMINATOR (`\0`), so
/// `CString::new` appends a trailing `\0` and returns `Err` if `text` already
/// contains an interior `\0` byte.
fn to_c_string(text: &str) -> Result<CString, String> {
    CString::new(text).map_err(|_| "string contains an interior NUL byte".to_string())
}

/// Safe wrapper around `c_count_char`.
fn count_byte_in_c(text: &str, target: u8) -> Result<usize, String> {
    let c_text = to_c_string(text)?;
    // SAFETY: `c_text.as_ptr()` points to a valid NUL-terminated C string that
    // stays alive for the entire duration of the `c_count_char` call.
    Ok(unsafe { c_count_char(c_text.as_ptr(), target) })
}

// --- Who frees what? RAII ownership of a C-allocated buffer ---
//
// Golden rule of FFI memory management: **whichever allocator allocated a block
// of memory must be the one to free it.** Never pass a `malloc`-allocated C
// pointer to Rust's `Box::from_raw` or `CString::from_raw`, because C and Rust
// may use completely different allocators (especially on Windows!).
//
// Wrapping the raw C pointer in a small RAII struct whose `Drop` calls
// `c_free_string` guarantees the C buffer is ALWAYS freed by C -- even if
// UTF-8 validation fails or a function returns early.

struct COwnedString {
    ptr: *mut c_char,
}

impl COwnedString {
    /// Wraps a non-null pointer allocated by `c_repeat_greeting` (C `malloc`).
    ///
    /// # Safety
    ///
    /// `ptr` must either be null or be a valid, NUL-terminated buffer returned
    /// by `c_repeat_greeting` that has not yet been freed and is exclusively
    /// owned by this wrapper.
    unsafe fn from_c_ptr(ptr: *mut c_char) -> Option<Self> {
        if ptr.is_null() {
            None
        } else {
            Some(Self { ptr })
        }
    }

    /// Borrows the NUL-terminated buffer as a `&CStr`.
    fn as_c_str(&self) -> &CStr {
        // SAFETY: `self.ptr` is guaranteed non-null and NUL-terminated by
        // `from_c_ptr`'s safety contract, and lives as long as `&self`.
        unsafe { CStr::from_ptr(self.ptr) }
    }
}

impl Drop for COwnedString {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` was allocated by C's `malloc` in
        // `c_repeat_greeting` and is freed exactly once here when dropped.
        unsafe {
            c_free_string(self.ptr);
        }
        self.ptr = ptr::null_mut();
    }
}

/// Calls `c_repeat_greeting`, copies the result into an owned Rust `String`,
/// and lets `COwnedString`'s `Drop` free the C buffer on C's side.
fn repeat_greeting_in_c(name: &str, times: usize) -> Result<String, String> {
    let c_name = to_c_string(name)?;

    // SAFETY: `c_name.as_ptr()` is a valid NUL-terminated C string. The
    // returned pointer is either null or freshly `malloc`-allocated by C.
    let raw = unsafe { c_repeat_greeting(c_name.as_ptr(), times) };

    // SAFETY: `raw` came directly from `c_repeat_greeting` and is not aliased
    // anywhere else; `guard` takes exclusive ownership to free it via C.
    let guard = unsafe { COwnedString::from_c_ptr(raw) }
        .ok_or_else(|| "C rejected greeting request (invalid count or name)".to_string())?;

    let utf8 = guard
        .as_c_str()
        .to_str()
        .map_err(|e| format!("C returned non-UTF-8 bytes: {e}"))?;
    Ok(utf8.to_string())
    // `guard` drops here, calling `c_free_string` on the C side!
}

/// Pure-Rust helper illustrating `CStr::from_bytes_with_nul` (checked under Miri).
fn decode_c_bytes(bytes: &[u8]) -> Result<&str, String> {
    let cstr = CStr::from_bytes_with_nul(bytes)
        .map_err(|_| "buffer must end with a single NUL terminator".to_string())?;
    cstr.to_str()
        .map_err(|e| format!("C bytes are not valid UTF-8: {e}"))
}

fn main() {
    let sample = [10, 20, 30];
    let weighted = weighted_sum(&sample);
    println!("C weighted sum of {sample:?}: {weighted}");

    let summary = summarize(&sample);
    println!(
        "C summary of {sample:?}: count = {}, sum = {}",
        summary.count, summary.sum
    );

    let r_count = count_byte_in_c("rust-interop", b'r').expect("no interior NUL in literal");
    println!("C count of 'r' in \"rust-interop\": {r_count}");

    let rejected_nul = count_byte_in_c("bad\0text", b'b').is_err();
    println!("Interior NUL rejected cleanly: {rejected_nul}");

    let greeting = repeat_greeting_in_c("Ada", 2).expect("valid greeting request");
    println!("C-allocated greeting (freed by C): {greeting:?}");

    let decoded = decode_c_bytes(b"NUL-terminated\0").expect("valid C bytes");
    println!("Decoded C bytes with CStr: {decoded}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. Use `build.rs` with the `cc` crate to compile C sources portably across
//    Linux (GCC/Clang), macOS (Clang), and Windows (MSVC).
// 2. Declare C signatures inside `unsafe extern "C" { ... }` (Rust 2024) and
//    mark shared structs `#[repr(C)]` so field layout matches C's ABI.
// 3. Convert Rust `&str` to NUL-terminated C strings with `CString::new`
//    (which rejects interior `\0` bytes) and borrow C strings with `&CStr`.
// 4. Never mix allocators: if C allocated a buffer with `malloc`, C must free
//    it with `free`. Wrap the raw pointer in a `Drop` guard so cleanup happens
//    automatically on every exit path.

#[cfg(test)]
mod tests {
    use super::*;

    // Pure-Rust FFI helpers run under both normal `cargo test` AND Miri.
    #[test]
    fn to_c_string_appends_nul_and_rejects_interior_nul() {
        let ok = to_c_string("rust").expect("valid string");
        assert_eq!(ok.as_bytes_with_nul(), b"rust\0");
        assert!(to_c_string("a\0b").is_err());
    }

    #[test]
    fn decode_c_bytes_validates_nul_and_utf8() {
        assert_eq!(decode_c_bytes(b"hello\0").expect("valid C bytes"), "hello");
        assert!(decode_c_bytes(b"no-nul").is_err());
        assert!(decode_c_bytes(b"two\0nuls\0").is_err());
        assert!(decode_c_bytes(&[0xff, 0x00]).is_err());
    }

    // Miri interprets Rust MIR and cannot execute compiled C object code, so
    // the tests that invoke `c_src/stats.c` run under native `cargo test`
    // (on Linux, macOS, and Windows in CI) and are skipped only under Miri.
    #[cfg(not(miri))]
    #[test]
    fn c_weighted_sum_and_summarize_match_expected() {
        assert_eq!(weighted_sum(&[]), 0);
        assert_eq!(weighted_sum(&[10, 20, 30]), 10 + 40 + 90);
        assert_eq!(weighted_sum(&[-5, 4]), -5 + 8);

        assert_eq!(summarize(&[]), StatsSummary { count: 0, sum: 0 });
        assert_eq!(summarize(&[10, 20, 30]), StatsSummary { count: 3, sum: 60 });
    }

    #[cfg(not(miri))]
    #[test]
    fn c_count_char_handles_matches_misses_and_interior_nul() {
        assert_eq!(count_byte_in_c("rust-interop", b'r'), Ok(2));
        assert_eq!(count_byte_in_c("", b'a'), Ok(0));
        assert_eq!(count_byte_in_c("hello", b'z'), Ok(0));
        assert!(count_byte_in_c("bad\0input", b'b').is_err());
    }

    #[cfg(not(miri))]
    #[test]
    fn c_repeat_greeting_allocates_copies_and_rejects_invalid_inputs() {
        assert_eq!(
            repeat_greeting_in_c("Ada", 1),
            Ok("Hello, Ada!".to_string())
        );
        assert_eq!(
            repeat_greeting_in_c("Ada", 2),
            Ok("Hello, Ada! Hello, Ada!".to_string())
        );
        assert!(repeat_greeting_in_c("Ada", 0).is_err());
        assert!(repeat_greeting_in_c("Ada", 17).is_err());
        assert!(repeat_greeting_in_c("Bad\0Name", 1).is_err());
    }
}
