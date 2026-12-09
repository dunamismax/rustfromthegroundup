//! # Exercise 3: Make a Trait Dyn Compatible (`E0038`)
//!
//! This starter fails to compile with error `E0038` because `Widget::duplicate`
//! returns `Self` by value, which prevents Rust from building a `dyn Widget`
//! vtable. Run `cargo check -p x31-3-e0038-fix-dyn-compatible`, read the error,
//! and change `duplicate(&self)` on both the trait and `Chip` to return
//! `Box<dyn Widget>` so `clone_first` compiles cleanly.

pub trait Widget {
    fn label(&self) -> &str;
    // Returning `Box<dyn Widget>` has a fixed two-word pointer size, so
    // `Widget` is now dyn compatible.
    fn duplicate(&self) -> Box<dyn Widget>;
}

pub struct Chip {
    pub text: String,
}

impl Widget for Chip {
    fn label(&self) -> &str {
        &self.text
    }

    fn duplicate(&self) -> Box<dyn Widget> {
        Box::new(Self {
            text: self.text.clone(),
        })
    }
}

pub fn clone_first(widgets: &[&dyn Widget]) -> Option<Box<dyn Widget>> {
    match widgets.first() {
        Some(w) => Some(w.duplicate()),
        None => None,
    }
}
