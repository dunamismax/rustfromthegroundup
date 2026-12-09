//! # Lesson 35: Lifetimes in Depth
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Holding borrowed references inside structs with lifetime parameters,
//! writing `impl<'a>` methods, separating independent lifetimes (`<'a, 'b>`),
//! understanding the `'static` lifetime, and reading lifetime errors including
//! `E0106`.
//!
//! Run it with: `cargo run -p l35-lifetimes-in-depth`

// --- LESSON START ---

// --- Part 1: Owned Struct First, Then a Borrowing Struct ---
//
// In Lesson 19, every struct held OWNED data like `String`. An owned struct
// copies text onto the heap and lives completely independently of any source:
struct OwnedExcerpt {
    heading: String,
    body: String,
}

impl OwnedExcerpt {
    fn new(heading: &str, body: &str) -> Self {
        Self {
            heading: String::from(heading),
            body: String::from(body),
        }
    }
}

// What if you want a lightweight view into an existing document WITHOUT
// copying any bytes onto the heap? You store `&str` slices in the struct --
// and you MUST declare a LIFETIME PARAMETER (`<'a>`) on the struct definition!
//
// Read `struct Excerpt<'a>` as: "an `Excerpt` cannot outlive the references
// labeled `'a` that it borrows from." Omitting `<'a>` on a struct field fails
// to compile with `E0106`.
#[derive(Debug)]
struct Excerpt<'a> {
    heading: &'a str,
    body: &'a str,
}

// Just like generic types (`impl<T> Tagged<T>` in Lesson 29), an `impl` block
// for a borrowing struct declares `<'a>` after `impl` and uses it on the type:
impl<'a> Excerpt<'a> {
    fn from_lines(source: &'a str) -> Option<Self> {
        let mut lines = source.lines();
        let heading = lines.next()?;
        let body = lines.next()?;
        Some(Self { heading, body })
    }

    // Method lifetime elision rule (Lesson 16): when `&self` is present and
    // you omit lifetimes on the return type, Rust ties the output `&str` to
    // `&self` (the borrow of the struct).
    fn heading(&self) -> &str {
        self.heading
    }

    // Writing `-> &'a str` explicitly ties the returned slice to the ORIGINAL
    // source text `'a`, NOT just to `&self` -- so the returned `&str` can even
    // outlive the `Excerpt` struct itself!
    fn body_from_source(&self) -> &'a str {
        self.body
    }
}

// --- Part 2: Independent Lifetimes ---
//
// If a function takes two references but only ever returns the first one, do
// NOT put `'a` on both parameters! Give `primary` and the return type `'a`,
// and leave `_note: &str` unannotated (Rust gives it its own independent
// lifetime). That tells the borrow checker the returned slice depends ONLY on
// `primary`, so `_note` can be dropped as soon as the call finishes.
fn keep_primary<'a>(primary: &'a str, _note: &str) -> &'a str {
    primary
}

// Combining lifetimes, type parameters, and trait bounds in one signature:
// lifetimes always come FIRST inside `<'a, T>`, followed by type parameters.
fn tagged_longer<'a, T: std::fmt::Debug>(tag: &T, left: &'a str, right: &'a str) -> String {
    let winner = if left.len() >= right.len() {
        left
    } else {
        right
    };
    format!("[tag={tag:?}] {winner}")
}

// --- Part 3: The `'static` Lifetime ---
//
// The STATIC LIFETIME (`'static`) means a reference is valid for the ENTIRE
// duration of the running program. Every string literal has type `&'static str`
// because its bytes are stored directly inside the compiled binary:
fn course_banner() -> &'static str {
    "Rust From The Ground Up"
}

// Tip for reading lifetime errors:
// 1. `E0106` ("missing lifetime specifier"): a struct field or multi-input
//    function return needs an explicit `'a`.
// 2. `E0597` ("does not live long enough"): a borrowing struct or reference
//    outlived the owned value it points into.
// 3. Beware adding `'static` just because a compiler note mentions it -- most
//    of the time the right fix is either an owned `String` or a regular `'a`.

fn main() {
    let document = String::from("Intro\nLifetimes keep borrows valid.\nMore text.");

    // 1. Owned struct (allocates copies) vs borrowing struct (zero allocation).
    let owned = OwnedExcerpt::new("Intro", "Lifetimes keep borrows valid.");
    println!("Owned excerpt: {} -> {}", owned.heading, owned.body);

    let body_slice: &str;
    {
        let excerpt = Excerpt::from_lines(&document)
            .expect("document literal always contains at least two lines");
        println!(
            "Borrowed excerpt: {} -> {}",
            excerpt.heading(),
            excerpt.body
        );
        // Because `body_from_source` returns `&'a str`, `body_slice` remains
        // valid even after `excerpt` is dropped at the end of this block!
        body_slice = excerpt.body_from_source();
    }
    println!("Longer body line survives temporary &self: {body_slice}");

    // 2. Separate lifetimes `<'a, 'b>`: `temp` is dropped inside the block,
    //    yet `kept` stays valid outside because it borrows only `outer`.
    let outer = String::from("outer text");
    let kept: &str;
    {
        let temp = String::from("short-lived note");
        kept = keep_primary(&outer, &temp);
    }
    println!("Independent lifetimes ('a, 'b): {kept}");

    // 3. `'static` lifetime for string literals.
    let banner: &'static str = course_banner();
    println!("Static banner: {banner}");

    // 4. Combining lifetimes and generic trait bounds.
    println!(
        "Tagged longer: {}",
        tagged_longer(&"cmp", "short", "borrowing")
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Any struct holding a reference needs a lifetime parameter (`struct View<'a>`)
//   promising the struct cannot outlive the borrowed data (`E0106` if omitted).
// - Implement methods with `impl<'a> View<'a>`; returning `&'a str` ties the
//   result to the source data rather than just to `&self`.
// - Use separate lifetimes (`<'a, 'b>`) when inputs have independent scopes so
//   a short-lived borrow does not restrict the returned reference.
// - `'static` means valid for the entire program (such as string literals), not
//   a magic cure-all for borrow-checker errors.
// - Inside angle brackets, lifetimes always come before type parameters:
//   `fn f<'a, T: Debug>(...)`.

// Automated tests (`cargo test -p l35-lifetimes-in-depth`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{Excerpt, OwnedExcerpt, course_banner, keep_primary, tagged_longer};

    #[test]
    fn owned_and_borrowed_excerpts_match_and_handle_short_input() {
        let owned = OwnedExcerpt::new("H1", "Body");
        assert_eq!(owned.heading, "H1");
        assert_eq!(owned.body, "Body");

        let doc = String::from("H1\nBody");
        let body_out: &str;
        {
            let ex = Excerpt::from_lines(&doc).expect("two lines");
            assert_eq!(ex.heading(), "H1");
            body_out = ex.body_from_source();
        }
        assert_eq!(body_out, "Body");

        assert!(Excerpt::from_lines("only one line").is_none());
    }

    #[test]
    fn independent_lifetimes_allow_dropping_second_argument_early() {
        let long_lived = String::from("stays alive");
        let chosen: &str;
        {
            let short_lived = String::from("dropped soon");
            chosen = keep_primary(&long_lived, &short_lived);
        }
        assert_eq!(chosen, "stays alive");
    }

    #[test]
    fn static_banner_and_tagged_longer_work() {
        assert_eq!(course_banner(), "Rust From The Ground Up");
        assert_eq!(tagged_longer(&42, "hi", "world"), "[tag=42] world");
        assert_eq!(tagged_longer(&"tie", "same", "size"), "[tag=\"tie\"] same");
    }
}
