//! # Exercise 3: Fix a Missing Trait Implementation (`E0277`)
//!
//! This starter fails to compile with error `E0277` because `Note` does not
//! implement the `Card` trait required by `render_card`. Run
//! `cargo check -p x30-3-e0277-fix-missing-bound`, read the compiler error,
//! and implement `Card` for `Note` so `render_card` compiles cleanly.

pub trait Card {
    fn text(&self) -> String;
}

pub struct Note {
    pub body: String,
}

// Implementing `Card` for `Note` satisfies the `T: Card` bound on `render_card`.
impl Card for Note {
    fn text(&self) -> String {
        self.body.clone()
    }
}

pub fn render_card<T: Card>(item: &T) -> String {
    format!("[Card] {}", item.text())
}

pub fn preview_note(note: &Note) -> String {
    render_card(note)
}
