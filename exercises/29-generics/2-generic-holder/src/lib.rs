//! # Exercise 2: A Generic `Holder<T>` Struct
//!
//! Complete the generic struct `Holder<T>`:
//! - `Holder::new(value: T) -> Self`: store `value`.
//! - `get(&self) -> &T`: borrow the stored value.
//! - `set(&mut self, value: T)`: replace the stored value in place.
//! - `into_inner(self) -> T`: consume the holder and return its value.
//! - On `impl Holder<i32>` only: `doubled(&self) -> i32` returning `value * 2`.

#[derive(Debug)]
pub struct Holder<T> {
    value: T,
}

impl<T> Holder<T> {
    pub fn new(value: T) -> Self {
        let _ = value;
        todo!()
    }

    pub fn get(&self) -> &T {
        let _ = &self.value;
        todo!()
    }

    pub fn set(&mut self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn into_inner(self) -> T {
        todo!()
    }
}

impl Holder<i32> {
    pub fn doubled(&self) -> i32 {
        todo!()
    }
}
