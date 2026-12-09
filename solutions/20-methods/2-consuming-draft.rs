//! # Exercise 2: Mutating and Consuming Methods on `DraftNote`
//!
//! Complete `impl DraftNote` below:
//! - `DraftNote::new(title: String) -> Self`: start a draft with `title` and
//!   an empty `body`.
//! - `append(&mut self, text: &str)`: append `text` to `body` (if `body` is
//!   not empty, insert a single space `' '` before `text`).
//! - `char_count(&self) -> usize`: return the number of Unicode characters in
//!   `body`.
//! - `publish(self) -> String`: consume the draft and return
//!   `format!("{}: {}", self.title, self.body)`.

#[derive(Debug)]
pub struct DraftNote {
    title: String,
    body: String,
}

impl DraftNote {
    pub fn new(title: String) -> Self {
        Self {
            title,
            body: String::new(),
        }
    }

    pub fn append(&mut self, text: &str) {
        if !self.body.is_empty() {
            self.body.push(' ');
        }
        self.body.push_str(text);
    }

    pub fn char_count(&self) -> usize {
        self.body.chars().count()
    }

    pub fn publish(self) -> String {
        // Taking `self` by value consumes the draft so it cannot be edited after publishing.
        format!("{}: {}", self.title, self.body)
    }
}
