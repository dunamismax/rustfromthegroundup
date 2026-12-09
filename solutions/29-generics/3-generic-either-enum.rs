//! # Exercise 3: A Generic `Either<L, R>` Enum
//!
//! Implement three methods on the generic enum `Either<L, R>`:
//! - `is_left(&self) -> bool`: return `true` for `Either::Left(_)`.
//! - `is_right(&self) -> bool`: return `true` for `Either::Right(_)`.
//! - `swap(self) -> Either<R, L>`: turn `Left(l)` into `Right(l)` and
//!   `Right(r)` into `Left(r)`.

#[derive(Debug)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L, R> Either<L, R> {
    pub fn is_left(&self) -> bool {
        matches!(self, Self::Left(_))
    }

    pub fn is_right(&self) -> bool {
        matches!(self, Self::Right(_))
    }

    pub fn swap(self) -> Either<R, L> {
        // Notice the return type flips `<L, R>` to `<R, L>` so each inner value
        // moves into the opposite variant with zero copying.
        match self {
            Self::Left(left) => Either::Right(left),
            Self::Right(right) => Either::Left(right),
        }
    }
}
