//! # Exercise 3: Score a Mini-Quiz from `BufRead`
//!
//! Implement `score_from_reader`: given 3 multiplication pairs and an input
//! `reader: &mut impl BufRead`, read lines until you get a valid `u32` answer
//! for each question (ignoring blank lines and non-numeric text, and stopping
//! early on EOF `Ok(0)`). Return `(correct, answered)`.

use std::io::BufRead;

pub fn score_from_reader(questions: [(u32, u32); 3], reader: &mut impl BufRead) -> (usize, usize) {
    let _ = questions;
    let _ = reader;
    todo!()
}
