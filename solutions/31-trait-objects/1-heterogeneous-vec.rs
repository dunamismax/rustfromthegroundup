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
        format!("# {}", self.text)
    }
}

impl Printable for Bullet {
    fn format_line(&self) -> String {
        format!("- {}", self.text)
    }
}

pub fn make_item(is_heading: bool, text: &str) -> Box<dyn Printable> {
    // Both branches coerce to the same `Box<dyn Printable>` trait object type.
    if is_heading {
        Box::new(Heading {
            text: String::from(text),
        })
    } else {
        Box::new(Bullet {
            text: String::from(text),
        })
    }
}

pub fn render_all(items: &[Box<dyn Printable>]) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        out.push(item.format_line());
    }
    out
}
