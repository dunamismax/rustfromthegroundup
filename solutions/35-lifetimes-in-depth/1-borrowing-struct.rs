//! # Exercise 1: A Borrowing `LineView<'a>` Struct
//!
//! Complete `LineView<'a>` so it borrows text without allocating:
//! - `LineView::new(number: usize, text: &'a str) -> Self`
//! - `trimmed(&self) -> &'a str`: return `self.text.trim()` tied to `'a`.
//! - `first_word(&self) -> &'a str`: return the first whitespace-separated
//!   word of `self.text` tied to `'a`, or `""` if `self.text` is blank.

#[derive(Debug)]
pub struct LineView<'a> {
    pub number: usize,
    pub text: &'a str,
}

impl<'a> LineView<'a> {
    pub fn new(number: usize, text: &'a str) -> Self {
        Self { number, text }
    }

    pub fn trimmed(&self) -> &'a str {
        // Returning `&'a str` ties the output to the original borrowed string
        // rather than to the temporary `&self` borrow.
        self.text.trim()
    }

    pub fn first_word(&self) -> &'a str {
        self.text.split_whitespace().next().unwrap_or("")
    }
}
