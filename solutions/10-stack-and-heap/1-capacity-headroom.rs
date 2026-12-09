//! # Exercise 1: Measure Spare Heap Capacity
//!
//! Implement `spare_capacity`: create a `String` using
//! `String::with_capacity(reserved)`, append `text` with `.push_str(text)`,
//! and return how many unused bytes remain in its heap buffer
//! (`buffer.capacity() - buffer.len()`).

pub fn spare_capacity(text: &str, reserved: usize) -> usize {
    let mut buffer = String::with_capacity(reserved);
    buffer.push_str(text);
    // `capacity()` is always `>= len()`, so this subtraction cannot underflow.
    buffer.capacity() - buffer.len()
}
