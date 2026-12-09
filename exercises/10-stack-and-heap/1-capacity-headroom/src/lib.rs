//! # Exercise 1: Measure Spare Heap Capacity
//!
//! Implement `spare_capacity`: create a `String` using
//! `String::with_capacity(reserved)`, append `text` with `.push_str(text)`,
//! and return how many unused bytes remain in its heap buffer
//! (`buffer.capacity() - buffer.len()`).

pub fn spare_capacity(text: &str, reserved: usize) -> usize {
    let _ = text;
    let _ = reserved;
    todo!()
}
