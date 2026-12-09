//! # Lesson 30: Traits
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Defining shared behavior with traits, implementing traits for custom types,
//! default method implementations, constraining generics with trait bounds and
//! `where` clauses, `impl Trait` shorthand, and why a missing bound fails with
//! `E0277`.
//!
//! Run it with: `cargo run -p l30-traits`

// --- LESSON START ---

// --- Part 1: Concrete Types First ---
//
// Suppose a learning site displays two kinds of content: articles and videos.
// Without a trait, you can write a separate concrete formatting function for
// each struct, but you cannot write ONE helper that accepts either type.
#[derive(Debug)]
struct Article {
    title: String,
    author: String,
    words: usize,
}

#[derive(Debug)]
struct Video {
    title: String,
    host: String,
    minutes: u32,
}

fn format_article_concrete(article: &Article) -> String {
    format!("{} by {}", article.title, article.author)
}

fn format_video_concrete(video: &Video) -> String {
    format!("{} ({}m)", video.title, video.minutes)
}

// --- Part 2: Defining and Implementing a Trait ---
//
// A TRAIT defines a shared contract of methods that different types can agree
// to provide.
//
// - `headline(&self) -> String` has no body: every type implementing `Summary`
//   MUST write its own `headline`.
// - `badge(&self) -> String` HAS a body: it is a DEFAULT METHOD. Types get it
//   automatically for free, and can either inherit it or override it.
trait Summary {
    fn headline(&self) -> String;

    fn badge(&self) -> String {
        format!("[Summary] {}", self.headline())
    }
}

// `Article` implements `Summary` and inherits the default `badge()` method.
impl Summary for Article {
    fn headline(&self) -> String {
        format!("{} by {} ({} words)", self.title, self.author, self.words)
    }
}

// `Video` implements `Summary` AND overrides `badge()` with its own format.
impl Summary for Video {
    fn headline(&self) -> String {
        format!("{} -- host: {}", self.title, self.host)
    }

    fn badge(&self) -> String {
        format!("[Video | {}m] {}", self.minutes, self.headline())
    }
}

// --- Part 3: Trait Bounds, `impl Trait`, and `where` Clauses ---
//
// In Lesson 29, a plain generic `fn card<T>(item: &T)` knew nothing about `T`
// so it could not call `.badge()`. A TRAIT BOUND restricts `T` to types that
// implement a specific trait.
//
// Shorthand syntax: `&impl Summary` means "a reference to any concrete type
// that implements `Summary`".
fn format_card_line(item: &impl Summary) -> String {
    format!("-> {}", item.badge())
}

// Explicit generic trait bound syntax: `<T: Summary>`.
// Using one type parameter `T` for both `first` and `second` guarantees BOTH
// arguments have the exact same concrete type (two `Article`s or two `Video`s,
// never one of each).
fn join_same_kind_headlines<T: Summary>(first: &T, second: &T) -> String {
    format!("{} | {}", first.headline(), second.headline())
}

// Multiple bounds are combined with `+`. When bounds get long, move them into
// a WHERE CLAUSE after the return type so the signature stays readable.
fn debug_and_headline<T>(item: &T) -> String
where
    T: Summary + std::fmt::Debug,
{
    format!("{item:?} => {}", item.headline())
}

// `-> impl Summary` in return position means "this function returns SOME single
// concrete type that implements `Summary`, without naming it in the signature."
// Note: every return path in the function must still return the SAME concrete
// type (Lesson 31 shows `Box<dyn Summary>` when you need different types at
// runtime).
fn starter_article() -> impl Summary {
    Article {
        title: String::from("Quick Start"),
        author: String::from("Team"),
        words: 300,
    }
}

fn main() {
    let article = Article {
        title: String::from("Rust Basics"),
        author: String::from("Ada"),
        words: 850,
    };
    let second_article = Article {
        title: String::from("Traits Explained"),
        author: String::from("Lin"),
        words: 1100,
    };
    let video = Video {
        title: String::from("Ownership in 10 Minutes"),
        host: String::from("Grace"),
        minutes: 12,
    };

    // 1. Concrete functions work for one struct at a time.
    println!("Concrete article: {}", format_article_concrete(&article));
    println!("Concrete video: {}", format_video_concrete(&video));

    // 2. Default method vs overridden method.
    println!("Article badge (default): {}", article.badge());
    println!("Video badge (overridden): {}", video.badge());

    // 3. One `impl Summary` function accepts BOTH `Article` and `Video`!
    //    (Passing a type that does NOT implement `Summary` fails with `E0277`.)
    println!("Card line: {}", format_card_line(&article));
    println!("Card line: {}", format_card_line(&video));

    // 4. Generic `<T: Summary>` requiring both arguments to share type `T`.
    println!(
        "Same-type pair: {}",
        join_same_kind_headlines(&article, &second_article)
    );

    // 5. Multiple trait bounds via a `where` clause (`Summary + Debug`).
    println!("Debug summary: {}", debug_and_headline(&video));

    // 6. Returning `impl Summary`.
    let intro = starter_article();
    println!("Returned impl Summary: {}", intro.badge());
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - A trait declares shared methods that multiple concrete types can implement
//   with `impl TraitName for TypeName`.
// - Default methods provide a fallback implementation inside the `trait` block;
//   types can inherit them or override them.
// - Trait bounds (`<T: Summary>` or `&impl Summary`) tell the compiler what
//   capabilities a generic type must have; passing a type that does not satisfy
//   the bound fails with `E0277`.
// - Combine multiple bounds with `+` and move long bounds into a `where` clause.
// - `-> impl Trait` returns one hidden concrete type that implements the trait;
//   still resolved at compile time via monomorphization.

// Automated tests (`cargo test -p l30-traits`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{
        Article, Summary, Video, debug_and_headline, format_article_concrete, format_card_line,
        format_video_concrete, join_same_kind_headlines, starter_article,
    };

    #[test]
    fn default_and_overridden_badge_methods_behave_as_documented() {
        let article = Article {
            title: String::from("Slices"),
            author: String::from("Ada"),
            words: 500,
        };
        let video = Video {
            title: String::from("Borrowing"),
            host: String::from("Grace"),
            minutes: 8,
        };

        assert_eq!(format_article_concrete(&article), "Slices by Ada");
        assert_eq!(format_video_concrete(&video), "Borrowing (8m)");
        assert_eq!(article.badge(), "[Summary] Slices by Ada (500 words)");
        assert_eq!(video.badge(), "[Video | 8m] Borrowing -- host: Grace");
    }

    #[test]
    fn trait_bound_helpers_work_across_implementing_types() {
        let a1 = Article {
            title: String::from("One"),
            author: String::from("A"),
            words: 100,
        };
        let a2 = Article {
            title: String::from("Two"),
            author: String::from("B"),
            words: 200,
        };
        let v = Video {
            title: String::from("Clip"),
            host: String::from("C"),
            minutes: 5,
        };

        assert_eq!(format_card_line(&a1), "-> [Summary] One by A (100 words)");
        assert_eq!(format_card_line(&v), "-> [Video | 5m] Clip -- host: C");
        assert_eq!(
            join_same_kind_headlines(&a1, &a2),
            "One by A (100 words) | Two by B (200 words)"
        );
        assert!(debug_and_headline(&v).contains("Clip -- host: C"));
        assert!(debug_and_headline(&v).starts_with("Video {"));
    }

    #[test]
    fn starter_article_returns_impl_summary() {
        let item = starter_article();
        assert_eq!(item.headline(), "Quick Start by Team (300 words)");
        assert_eq!(item.badge(), "[Summary] Quick Start by Team (300 words)");
    }
}
