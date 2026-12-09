//! # Lesson 16: Lifetimes: First Look
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! Why a reference can never outlive the value it borrows (`E0597`), how
//! lifetime annotations (`'a`) connect input and output references (`E0106`),
//! how lifetime elision handles single-reference functions automatically, and
//! when to return an owned value instead of a reference.
//!
//! Run it with: `cargo run -p l16-lifetimes-first-look`

// --- LESSON START ---

// --- Part 1: Every Reference Has a Lifetime ---
//
// Every reference in Rust has a LIFETIME: the stretch of code during which
// that reference is guaranteed to point at valid, still-alive data.
//
// The borrow checker's rule is simple: a reference must NEVER outlive the
// owner it points to. A reference pointing at freed memory is called a
// DANGLING REFERENCE, and Rust stops it at compile time with `E0597`:
//
//   DANGEROUS (FORBIDDEN -- error E0597):
//   outer scope:  let r: &str;
//                 {                                  STACK          HEAP
//                     let temp = String::from("hi"); | temp ------->| "hi" |
//                     r = temp.as_str();             | r -> temp    +------+
//                 }  <-- `temp` is freed here!
//                 println!("{r}");  <-- DANGLING REFERENCE to freed heap memory!
//
//   SAFE (owner lives at least as long as every borrow):
//   |-------------------- owner (`outer`) is alive --------------------|
//       |---------- borrow (`r = &outer`) is alive ----------|

// --- Part 2: Lifetime Elision (Why Lesson 14 Needed No `'a`) ---
//
// When a function takes ONE reference and returns a reference, the returned
// reference can only come from that single input. Through LIFETIME ELISION,
// the compiler automatically fills in `fn trim_word<'a>(text: &'a str) -> &'a str`
// so you do not have to write `'a` yourself.
fn trim_word(text: &str) -> &str {
    text.trim()
}

// --- Part 3: Explicit Lifetime Annotations (`'a`) ---
//
// When a function takes TWO references and returns one of them, the compiler
// cannot guess which input the returned reference borrows from, so omitting
// lifetimes fails with `E0106`.
//
// Adding a LIFETIME ANNOTATION `'a` does NOT change how long any value lives.
// It simply states a contract for the borrow checker:
//   "The returned `&str` stays valid for as long as BOTH `left` and `right`
//    are valid (the overlap -- i.e., the shorter of the two lifetimes)."
//
//   |------------------ outer ("long outer string") ------------------|
//        |--------- inner ("tiny") ---------|
//        |--- best = longer(&outer, &inner) ---|   <-- valid inside overlap!
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

// Another common two-input pattern: return a trimmed primary string if it is
// non-empty, otherwise fall back to a second borrowed string.
fn first_or_fallback<'a>(primary: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = primary.trim();
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}

// Notice that `'a` only needs to link parameters that can ACTUALLY be returned!
// Here `_ignored` has its own independent lifetime, so the returned `&str`
// stays tied ONLY to `first` and can even outlive `_ignored`!
fn choose_first<'a>(first: &'a str, _ignored: &str) -> &'a str {
    first
}

// --- Part 4: Creating New Data? Return an Owned Type, Not a Reference ---
//
// You can NEVER return `&String` or `&str` pointing to a `String` created
// inside the function, because that local `String` is freed the moment the
// function returns! Whenever a function constructs new text, return `String`.
fn build_label(prefix: &str, name: &str) -> String {
    format!("[{prefix}] {name}")
}

fn main() {
    // 1. Lifetime elision with a single input reference:
    let padded = String::from("   hello   ");
    println!("Elided lifetime trim_word: '{}'", trim_word(&padded));

    // 2. Explicit `'a` with two inputs in the same scope:
    let a = String::from("rust");
    let b = String::from("ownership");
    println!("Longer of '{a}' and '{b}': '{}'", longer(&a, &b));

    // 3. Nested scopes: `best` is used while BOTH `outer` and `inner` are alive:
    let outer = String::from("long outer string");
    {
        let inner = String::from("tiny");
        let best = longer(&outer, &inner);
        println!("Inside overlapping scopes, longer is: '{best}'");
    }

    // 4. Fallback helper returning one of two borrows:
    let chosen = first_or_fallback("   ", "default-title");
    println!("First non-empty choice: '{chosen}'");

    // 5. Independent parameter lifetime: `kept` outlives `short_lived`!
    let survivor = String::from("outer survives");
    let kept: &str;
    {
        let short_lived = String::from("temporary");
        kept = choose_first(&survivor, &short_lived);
    } // `short_lived` is freed here, but `kept` only borrows `survivor`!
    println!("Returned slice outlives inner temporary: '{kept}'");

    // 6. Newly built text is returned by value (`String`), never as a dangling ref:
    let label = build_label("info", "ready");
    println!("Owned label returned safely: '{label}'");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Every reference has a lifetime; the borrow checker guarantees no reference
//   can outlive its owner (`E0597` catches dangling references at compile time).
// - Lifetime elision automatically infers `'a` for functions with a single
//   input reference and an output reference.
// - When a function takes multiple references and returns a reference, write
//   `<'a>` to tell the borrow checker which input(s) the return value may
//   borrow from (`E0106` if omitted).
// - Lifetime annotations describe relationships -- they never extend how long
//   a value lives. When a function builds new data, return an owned value.

// Automated tests (`cargo test -p l16-lifetimes-first-look`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{build_label, choose_first, first_or_fallback, longer, trim_word};

    #[test]
    fn elided_and_annotated_borrows_return_expected_slices() {
        assert_eq!(trim_word("  rust  "), "rust");
        assert_eq!(longer("short", "longer"), "longer");
        assert_eq!(longer("same", "size"), "same");
        assert_eq!(first_or_fallback("  hi ", "fallback"), "hi");
        assert_eq!(first_or_fallback("   ", "fallback"), "fallback");
    }

    #[test]
    fn returned_reference_tied_only_to_first_outlives_second() {
        let outer = String::from("still here");
        let kept: &str;
        {
            let inner = String::from("gone soon");
            kept = choose_first(&outer, &inner);
        }
        assert_eq!(kept, "still here");
    }

    #[test]
    fn builds_owned_label_safely() {
        assert_eq!(build_label("warn", "low disk"), "[warn] low disk");
    }
}
