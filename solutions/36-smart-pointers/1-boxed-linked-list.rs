//! # Exercise 1: A Boxed Linked List
//!
//! Complete the methods on the recursive `List` enum:
//! - `push_front(self, value: i32) -> Self`: prepend `value` onto the front of
//!   the list using `Box::new(self)`.
//! - `sum(&self) -> i32`: return the sum of all integers stored in the list
//!   (`0` for `List::Nil`).
//! - `to_vec(&self) -> Vec<i32>`: collect all values in order into a `Vec<i32>`.

#[derive(Debug)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    pub fn push_front(self, value: i32) -> Self {
        Self::Cons(value, Box::new(self))
    }

    pub fn sum(&self) -> i32 {
        let mut total = 0;
        let mut cursor = self;
        while let Self::Cons(value, next) = cursor {
            total += *value;
            cursor = next;
        }
        total
    }

    pub fn to_vec(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut cursor = self;
        while let Self::Cons(value, next) = cursor {
            out.push(*value);
            cursor = next;
        }
        out
    }
}
