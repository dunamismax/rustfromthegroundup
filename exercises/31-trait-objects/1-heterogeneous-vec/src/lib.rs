//! # Exercise 1: Mixed Collections With `Box<dyn Printable>`
//!
//! Implement `Printable` for `Heading` and `Bullet`, plus two helper functions:
//! - `Heading::format_line(&self)` returns `format!("# {}", self.text)`.
//! - `Bullet::format_line(&self)` returns `format!("- {}", self.text)`.
//! - `make_item(is_heading: bool, text: &str) -> Box<dyn Printable>`: return a
//!   boxed `Heading` when `is_heading` is `true`, or a boxed `Bullet` otherwise.
//! - `render_all(items: &[Box<dyn Printable>]) -> Vec<String>`: format every
//!   item in order and collect the lines into a `Vec<String>`.

pub trait Printable {
    fn format_line(&self) -> String;
}

pub struct Heading {
    pub text: String,
}

pub struct Bullet {
    pub text: String,
}

impl Printable for Heading {
    fn format_line(&self) -> String {
        todo!()
    }
}

impl Printable for Bullet {
    fn format_line(&self) -> String {
        todo!()
    }
}

pub fn make_item(is_heading: bool, text: &str) -> Box<dyn Printable> {
    let _ = (is_heading, text);
    todo!()
}

pub fn render_all(items: &[Box<dyn Printable>]) -> Vec<String> {
    let _ = items;
    todo!()
}
