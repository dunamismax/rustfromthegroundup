//! # Lesson 32: Closures
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Writing inline anonymous functions with closure syntax, capturing variables
//! from the surrounding scope by shared reference, mutable reference, or move,
//! accepting closures with `Fn`, `FnMut`, and `FnOnce`, and returning closures
//! with `move` and `impl Fn`.
//!
//! Run it with: `cargo run -p l32-closures`

// --- LESSON START ---

// --- Part 1: Concrete Function Pointer vs Closures ---
//
// A regular function can be passed to another function as a function pointer
// (`fn(i32) -> i32`). That works when the behavior is fixed and does not need
// any extra data from the surrounding scope:
fn double_i32(x: i32) -> i32 {
    x * 2
}

fn apply_twice_concrete(value: i32, step: fn(i32) -> i32) -> i32 {
    step(step(value))
}

// But what if you want a tiny function that adds a runtime variable `offset`
// from your current function? A plain `fn` cannot read local variables from an
// enclosing function!
//
// A CLOSURE is an anonymous function written `|params| body` that CAN
// CAPTURE variables from the scope where it is defined. Unlike `fn`, a closure
// can usually infer its parameter and return types from how it is first called
// (once inferred, those types stay locked to that closure).

// --- Part 2: The Three Closure Traits (`Fn`, `FnMut`, `FnOnce`) ---
//
// Rust decides HOW a closure captures each variable automatically, picking the
// least restrictive option the body needs:
//
// 1. `Fn` -- borrows captured variables by shared reference (`&T`) or captures
//    nothing. Can be called as many times as you like without mutating state.
fn transform_all<F: Fn(i32) -> i32>(values: &[i32], transform: F) -> Vec<i32> {
    let mut out = Vec::new();
    for &v in values {
        out.push(transform(v));
    }
    out
}

// 2. `FnMut` -- borrows captured variables mutably (`&mut T`), so calling the
//    closure can update local state. Notice the parameter is `mut action: F`.
fn feed_values<F: FnMut(i32)>(values: &[i32], mut action: F) {
    for &v in values {
        action(v);
    }
}

// 3. `FnOnce` -- may take ownership of captured values and consume them when
//    called, so it is guaranteed to be callable AT MOST ONCE.
//
// Hierarchy: every `Fn` also implements `FnMut`, and every `FnMut` also
// implements `FnOnce`. Accepting `FnOnce` is the most flexible when you only
// call the closure once; accepting `Fn` is the most restrictive for callers.
fn run_once<F: FnOnce() -> String>(task: F) -> String {
    task()
}

// --- Part 3: Returning a Closure With `move` ---
//
// Placing the keyword `move` before the parameter list creates a MOVE CLOSURE:
// every variable it uses from the surrounding scope is moved (or copied, for
// `Copy` types like `i32`) into the closure itself.
//
// Returning a closure from a function almost always needs `move`, because the
// function's local variables (`delta`) are dropped when the function returns;
// borrowing `delta` would create a dangling reference!
fn make_adder(delta: i32) -> impl Fn(i32) -> i32 {
    move |x| x + delta
}

fn main() {
    // 1. Concrete function pointer (cannot capture local variables).
    let doubled = apply_twice_concrete(5, double_i32);
    println!("Concrete double twice: {doubled}");

    // 2. Capture by shared reference (`&offset`): implements `Fn`.
    //    `offset` stays readable right after creating and calling the closure.
    let offset = 5;
    let shifted = transform_all(&[10, 20, 30], |x| x + offset);
    println!("Captured by &: {shifted:?} (offset still {offset})");

    // 3. Capture by mutable reference (`&mut total`): implements `FnMut`.
    //    Once `feed_values` finishes, the mutable borrow of `total` ends and we
    //    can read `total` again.
    let mut total = 0;
    feed_values(&[10, 20, 30], |x| {
        total += x;
    });
    println!("Captured by &mut: running total = {total}");

    // 4. Capture by move: moving `draft` inside the body means this closure
    //    implements `FnOnce` (cannot be called a second time).
    let draft = String::from("draft");
    let report = run_once(|| {
        let consumed = draft;
        let len = consumed.len();
        format!("consumed '{consumed}' (len {len})")
    });
    println!("Captured by move (FnOnce): {report}");

    // 5. Returning a `move` closure with `-> impl Fn(...)`.
    let add_seven = make_adder(7);
    println!(
        "Returned move closure: 10 + 7 = {}, 25 + 7 = {}",
        add_seven(10),
        add_seven(25)
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Closures (`|x| x + offset`) are inline anonymous functions that can capture
//   variables from their surrounding scope and infer parameter/return types.
// - Rust automatically captures by `&T` (`Fn`), `&mut T` (`FnMut`), or by move
//   (`FnOnce`), choosing the least restrictive mode required by the body.
// - Every `Fn` is also `FnMut`, and every `FnMut` is also `FnOnce`.
// - Use `move |...| ...` when a closure must own its captured variables, such
//   as when returning `impl Fn(...)` from a function.

// Automated tests (`cargo test -p l32-closures`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{
        apply_twice_concrete, double_i32, feed_values, make_adder, run_once, transform_all,
    };

    #[test]
    fn concrete_function_pointer_and_fn_closure_work() {
        assert_eq!(apply_twice_concrete(3, double_i32), 12);

        let scale = 3;
        assert_eq!(transform_all(&[1, 2, 4], |x| x * scale), vec![3, 6, 12]);
        // Plain `fn` pointers also satisfy `Fn`!
        assert_eq!(transform_all(&[1, 2, 4], double_i32), vec![2, 4, 8]);
    }

    #[test]
    fn fnmut_closure_mutates_captured_state_across_calls() {
        let mut count = 0;
        let mut sum = 0;
        feed_values(&[4, 5, 6], |v| {
            count += 1;
            sum += v;
        });
        assert_eq!(count, 3);
        assert_eq!(sum, 15);
    }

    #[test]
    fn fnonce_and_returned_move_closure_own_captured_data() {
        let owned = String::from("owned");
        let summary = run_once(|| {
            let moved = owned;
            format!("moved:{moved}")
        });
        assert_eq!(summary, "moved:owned");

        let plus_ten = make_adder(10);
        assert_eq!(plus_ten(5), 15);
        assert_eq!(plus_ten(-3), 7);
    }
}
