//! # Exercise 3: Fix a Non-Exhaustive `match` (`E0004`)
//!
//! This starter fails to compile with error `E0004` because `compass_code`
//! matches on `Direction` without handling `Direction::West`. Run
//! `cargo check -p x21-3-e0004-fix-exhaustive-match`, read the compiler error,
//! and add the missing `Direction::West => 'W'` arm.

#[derive(Debug)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

pub fn compass_code(dir: &Direction) -> char {
    match dir {
        Direction::North => 'N',
        Direction::South => 'S',
        Direction::East => 'E',
        Direction::West => 'W',
    }
}
