//! # Lesson 31: Trait Objects
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Mixing different concrete types behind `dyn Trait` and `Box<dyn Trait>`,
//! comparing static dispatch with dynamic dispatch through vtables, choosing
//! between generics, enums, and trait objects, and why a non-dyn-compatible
//! trait fails with `E0038`.
//!
//! Run it with: `cargo run -p l31-trait-objects`

// --- LESSON START ---

// --- Part 1: Concrete Types and the Limitation of Generics ---
//
// Suppose a terminal UI renders two kinds of widgets: a `Button` and a `Label`.
// Each concrete type has its own fields and can be rendered on its own:
struct Button {
    caption: String,
}

struct Label {
    text: String,
}

trait Drawable {
    fn render(&self) -> String;
}

impl Drawable for Button {
    fn render(&self) -> String {
        format!("[{}]", self.caption)
    }
}

impl Drawable for Label {
    fn render(&self) -> String {
        self.text.clone()
    }
}

// With generics from Lesson 30, Rust uses STATIC DISPATCH: the compiler knows
// the exact concrete type `T` at compile time and monomorphizes a separate copy
// of `render_static` for `Button` and another for `Label`.
fn render_static<T: Drawable>(widget: &T) -> String {
    widget.render()
}

// Static dispatch is fast (zero indirection, can be inlined), EXCEPT a single
// `Vec<T>` can hold only ONE concrete type at a time -- either all `Button`s or
// all `Label`s, never both in the same `Vec`!

// --- Part 2: Trait Objects (`&dyn Trait` and `Box<dyn Trait>`) ---
//
// A TRAIT OBJECT (`dyn Drawable`) represents "some type that implements
// `Drawable`, whose exact concrete type is chosen at runtime."
//
// Because different concrete types can have different sizes in memory, a trait
// object must always sit behind a pointer:
// - `&dyn Drawable`: borrows an existing value of any `Drawable` type.
// - `Box<dyn Drawable>`: owns a value placed on the heap with `Box::new(...)`
//   (Lesson 36 explores `Box` and other smart pointers in depth).
//
// Under the hood, `&dyn Drawable` and `Box<dyn Drawable>` are two-word fat
// pointers (just like slices in Lesson 14):
//
//   +---------------+---------------+
//   |   data_ptr    |  vtable_ptr   |
//   +-------+-------+-------+-------+
//           |               |
//           v               v
//     [Button data]   [Button's VTABLE: drop, size, align, render()]
//
// Calling `widget.render()` looks up the function address in the VTABLE at
// runtime. That indirection is called DYNAMIC DISPATCH.
fn render_dynamic(widget: &dyn Drawable) -> String {
    widget.render()
}

// Now ONE `Vec<Box<dyn Drawable>>` can hold `Button`s and `Label`s together!
fn render_screen(widgets: &[Box<dyn Drawable>]) -> Vec<String> {
    let mut lines = Vec::new();
    for widget in widgets {
        lines.push(widget.render());
    }
    lines
}

// Dynamic dispatch also solves returning DIFFERENT concrete types from `if`
// branches -- something `-> impl Drawable` (Lesson 30) cannot do because `impl
// Trait` must resolve to one single concrete type at compile time.
fn make_widget(is_button: bool, text: &str) -> Box<dyn Drawable> {
    if is_button {
        Box::new(Button {
            caption: String::from(text),
        })
    } else {
        Box::new(Label {
            text: String::from(text),
        })
    }
}

// --- Part 3: Dyn Compatibility (`E0038`) and When Each Approach Fits ---
//
// Not every trait can be turned into `dyn Trait`. A trait is DYN COMPATIBLE
// (able to be used as a trait object) only when the compiler can build a fixed
// vtable for it. Methods that return `Self` by value (whose size varies per
// concrete type) or declare generic type parameters `<T>` break dyn
// compatibility and fail with `E0038`.
//
// Rule of thumb for choosing:
// 1. Default to generics / `impl Trait` (static dispatch): zero runtime cost.
// 2. Use an `enum` (Lesson 21) when you know the complete, fixed list of types
//    ahead of time -- no heap allocation and exhaustive `match` checking.
// 3. Use `dyn Trait` / `Box<dyn Trait>` when you need an open-ended,
//    heterogeneous collection or runtime-chosen concrete types.

fn main() {
    // 1. Concrete values first.
    let save_btn = Button {
        caption: String::from("Save"),
    };
    let status_lbl = Label {
        text: String::from("Status: ready"),
    };
    println!("Concrete button: {}", save_btn.render());
    println!("Concrete label: {}", status_lbl.render());

    // 2. Static dispatch vs borrowed trait object (`&dyn Drawable`).
    println!(
        "Static dispatch: {} / {}",
        render_static(&save_btn),
        render_static(&status_lbl)
    );
    println!(
        "Dynamic dispatch (&dyn): {} / {}",
        render_dynamic(&save_btn),
        render_dynamic(&status_lbl)
    );

    // 3. Heterogeneous `Vec<Box<dyn Drawable>>` mixing `Button` and `Label`.
    let screen: Vec<Box<dyn Drawable>> = vec![
        Box::new(Button {
            caption: String::from("Submit"),
        }),
        Box::new(Label {
            text: String::from("Welcome!"),
        }),
        Box::new(Button {
            caption: String::from("Cancel"),
        }),
    ];
    println!("Mixed screen:");
    for line in render_screen(&screen) {
        println!("  - {line}");
    }

    // 4. Returning different concrete types behind `Box<dyn Drawable>`.
    let widget = make_widget(false, "Notice: saved");
    println!("Factory widget: {}", widget.render());
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Static dispatch (`<T: Trait>` / `&impl Trait`) monomorphizes at compile
//   time with zero runtime indirection, but each `Vec<T>` holds only one type.
// - Trait objects (`&dyn Trait` and `Box<dyn Trait>`) use dynamic dispatch via
//   a two-word fat pointer `(data_ptr, vtable_ptr)` to mix different concrete
//   types at runtime.
// - `-> Box<dyn Trait>` lets a function return different concrete types from
//   different branches, unlike `-> impl Trait`.
// - A trait must be dyn compatible to be used with `dyn Trait`; methods
//   returning `Self` or taking generic parameters fail with `E0038`.
// - Prefer generics by default, enums for a closed set of variants, and trait
//   objects for open-ended heterogeneous collections.

// Automated tests (`cargo test -p l31-trait-objects`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{
        Button, Drawable, Label, make_widget, render_dynamic, render_screen, render_static,
    };

    #[test]
    fn static_and_dynamic_dispatch_produce_same_output() {
        let btn = Button {
            caption: String::from("OK"),
        };
        let lbl = Label {
            text: String::from("Done"),
        };

        assert_eq!(render_static(&btn), "[OK]");
        assert_eq!(render_dynamic(&btn), "[OK]");
        assert_eq!(render_static(&lbl), "Done");
        assert_eq!(render_dynamic(&lbl), "Done");
    }

    #[test]
    fn mixed_screen_renders_buttons_and_labels_in_order() {
        let widgets: Vec<Box<dyn Drawable>> = vec![
            make_widget(true, "Go"),
            make_widget(false, "Ready"),
            make_widget(true, "Stop"),
        ];
        assert_eq!(
            render_screen(&widgets),
            vec![
                String::from("[Go]"),
                String::from("Ready"),
                String::from("[Stop]"),
            ]
        );
    }
}
