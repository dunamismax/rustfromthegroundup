//! # Lesson 36: Smart Pointers
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Building recursive data structures with `Box<T>`, single-threaded shared
//! ownership with `Rc<T>`, interior mutability with `RefCell<T>`, breaking
//! reference cycles with `Weak<T>`, and why an unboxed recursive type fails
//! with `E0072`.
//!
//! Run it with: `cargo run -p l36-smart-pointers`

use std::cell::RefCell;
use std::rc::{Rc, Weak};

// --- LESSON START ---

// --- Part 1: `Box<T>` and Recursive Types ---
//
// A SMART POINTER is a struct that wraps a pointer to heap data together with
// extra metadata or ownership rules (you have already used two of them:
// `String` and `Vec<T>`!).
//
// `Box<T>` is the simplest smart pointer: it owns ONE value stored on the heap
// and frees it automatically when the `Box` goes out of scope.
//
// Why do recursive types need `Box`?
// If you write `enum IntList { Node(i32, IntList), Empty }`, Rust tries to
// compute how many bytes an `IntList` occupies on the stack: an `IntList`
// contains an `IntList` which contains an `IntList` ... infinite size (`E0072`)!
//
// Wrapping the recursive field in `Box<IntList>` breaks the cycle because a
// `Box` is ALWAYS a single pointer word on the stack:
//
//   Stack           Heap
//   +------+        +------+------+       +------+------+       +-------+
//   | head |------->|  10  | next |------>|  20  | next |------>| Empty |
//   +------+        +------+------+       +------+------+       +-------+
#[derive(Debug)]
enum IntList {
    Node(i32, Box<IntList>),
    Empty,
}

impl IntList {
    fn empty() -> Self {
        Self::Empty
    }

    fn push_front(self, value: i32) -> Self {
        Self::Node(value, Box::new(self))
    }

    fn len(&self) -> usize {
        let mut count = 0;
        let mut cursor = self;
        while let Self::Node(_, next) = cursor {
            count += 1;
            cursor = next;
        }
        count
    }

    fn to_vec(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut cursor = self;
        while let Self::Node(value, next) = cursor {
            out.push(*value);
            cursor = next;
        }
        out
    }
}

// --- Part 2: Shared Ownership With `Rc<T>` ---
//
// Normally every value in Rust has ONE owner (Lesson 11). When a single-
// threaded data structure (like a graph or shared configuration) genuinely
// needs multiple owners, `Rc<T>` provides REFERENCE COUNTING: it tracks how
// many handles point to the heap value and drops the value only when the last
// handle is dropped.
//
// Always write `Rc::clone(&shared)` rather than `shared.clone()` so readers
// see immediately that it is a cheap counter increment, NOT a deep copy!
// (For sharing across threads, Lesson 49 introduces thread-safe `Arc<T>`.)
fn demonstrate_rc_counts() -> (usize, usize, usize) {
    let config = Rc::new(String::from("theme=dark"));
    let start = Rc::strong_count(&config);
    let during = {
        let _view_a = Rc::clone(&config);
        let _view_b = Rc::clone(&config);
        Rc::strong_count(&config)
    };
    let after = Rc::strong_count(&config);
    (start, during, after)
}

// --- Part 3: Interior Mutability With `RefCell<T>` ---
//
// `Rc<T>` only hands out shared (`&T`) access. What if two owners need to
// mutate a shared buffer? `RefCell<T>` provides INTERIOR MUTABILITY: it lets
// you mutate the inner value through a shared `&RefCell<T>` by checking Rust's
// borrowing rules ("many readers OR one writer") at RUNTIME instead of compile
// time.
//
// - `.borrow()` returns a shared guard; `.borrow_mut()` returns a mutable
//   guard (and PANICS if an incompatible borrow is already active).
// - `.try_borrow_mut()` returns a `Result` so you can handle a conflict
//   without panicking.
// - Keep guards short-lived so they drop before the next borrow.
fn append_shared_logs() -> (Vec<String>, bool) {
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let worker_a = Rc::clone(&log);
    let worker_b = Rc::clone(&log);

    worker_a
        .borrow_mut()
        .push(String::from("worker-a: started"));
    worker_b
        .borrow_mut()
        .push(String::from("worker-b: finished"));

    // While a shared `.borrow()` is active, `.try_borrow_mut()` safely returns
    // `Err(...)` instead of panicking.
    let active_read = log.borrow();
    let conflict_caught = log.try_borrow_mut().is_err();
    let snapshot = active_read.clone();
    drop(active_read);

    (snapshot, conflict_caught)
}

// --- Part 4: Breaking Reference Cycles With `Weak<T>` ---
//
// If a parent holds an `Rc<Node>` to its child AND the child holds an `Rc<Node>`
// back to its parent, their strong counts never drop to zero -- a memory leak!
//
// A WEAK REFERENCE (`Weak<T>`, created via `Rc::downgrade(&rc)`) points to the
// same heap allocation WITHOUT incrementing `strong_count`. To read it, call
// `.upgrade()`, which returns `Option<Rc<T>>`: `Some(rc)` if the owner is still
// alive, or `None` once the last strong `Rc` has been dropped.
struct TreeNode {
    name: String,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    fn new(name: &str) -> Rc<Self> {
        Rc::new(Self {
            name: String::from(name),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    fn parent_name(&self) -> Option<String> {
        self.parent
            .borrow()
            .upgrade()
            .map(|parent| parent.name.clone())
    }
}

fn attach_child(parent: &Rc<TreeNode>, child: &Rc<TreeNode>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

fn main() {
    // 1. Recursive linked list using `Box<IntList>`.
    let list = IntList::empty()
        .push_front(30)
        .push_front(20)
        .push_front(10);
    println!("Boxed list: {:?} (len {})", list.to_vec(), list.len());

    // 2. Reference counting with `Rc<T>`.
    let (start, shared, after) = demonstrate_rc_counts();
    println!("Rc strong counts: start={start}, shared={shared}, after drop={after}");

    // 3. Shared interior mutability with `Rc<RefCell<T>>`.
    let (entries, caught) = append_shared_logs();
    println!("Rc<RefCell> shared log: {entries:?}");
    if caught {
        println!("try_borrow_mut while borrowed: Err (avoided panic)");
    }

    // 4. `Weak<T>` avoids parent <-> child reference cycles.
    let child = TreeNode::new("leaf");
    let alive_parent = {
        let root = TreeNode::new("root");
        attach_child(&root, &child);
        child.parent_name()
    };
    let after_drop_parent = child.parent_name();
    println!(
        "Weak parent upgrade: alive={alive_parent:?}, after parent drop={after_drop_parent:?}"
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `Box<T>` puts a single owned value on the heap with a fixed pointer size on
//   the stack, enabling recursive types that otherwise fail with `E0072`.
// - `Rc<T>` enables single-threaded shared ownership via reference counting;
//   use `Rc::clone(&x)` to increment the strong count without deep-copying.
// - `RefCell<T>` provides interior mutability with runtime borrow checking
//   (`.borrow()`, `.borrow_mut()`, and panic-free `.try_borrow_mut()`).
// - Combine `Rc<RefCell<T>>` when multiple owners in one thread need to mutate
//   shared state.
// - Use `Weak<T>` (`Rc::downgrade` + `.upgrade() -> Option<Rc<T>>`) for
//   back-pointers like child-to-parent links so cycles do not leak memory.

// Automated tests (`cargo test -p l36-smart-pointers`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{IntList, TreeNode, append_shared_logs, attach_child, demonstrate_rc_counts};

    #[test]
    fn boxed_linked_list_pushes_and_traverses_in_order() {
        let empty = IntList::empty();
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.to_vec(), Vec::<i32>::new());

        let list = empty.push_front(3).push_front(2).push_front(1);
        assert_eq!(list.len(), 3);
        assert_eq!(list.to_vec(), vec![1, 2, 3]);
    }

    #[test]
    fn rc_and_refcell_track_counts_and_runtime_borrows() {
        assert_eq!(demonstrate_rc_counts(), (1, 3, 1));

        let (entries, caught) = append_shared_logs();
        assert_eq!(
            entries,
            vec![
                String::from("worker-a: started"),
                String::from("worker-b: finished"),
            ]
        );
        assert!(caught);
    }

    #[test]
    fn weak_parent_pointer_upgrades_only_while_parent_is_alive() {
        let child = TreeNode::new("child");
        assert_eq!(child.parent_name(), None);

        {
            let parent = TreeNode::new("parent");
            attach_child(&parent, &child);
            assert_eq!(child.parent_name(), Some(String::from("parent")));
        }

        assert_eq!(child.parent_name(), None);
    }
}
