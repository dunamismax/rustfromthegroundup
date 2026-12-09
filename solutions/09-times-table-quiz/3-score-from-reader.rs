//! # Exercise 3: Score a Mini-Quiz from `BufRead`
//!
//! Implement `score_from_reader`: given 3 multiplication pairs and an input
//! `reader: &mut impl BufRead`, read lines until you get a valid `u32` answer
//! for each question (ignoring blank lines and non-numeric text, and stopping
//! early on EOF `Ok(0)`). Return `(correct, answered)`.

use std::io::BufRead;

pub fn score_from_reader(questions: [(u32, u32); 3], reader: &mut impl BufRead) -> (usize, usize) {
    let mut line = String::new();
    let mut correct: usize = 0;
    let mut answered: usize = 0;

    'quiz: for (a, b) in questions {
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(bytes) => {
                    if bytes == 0 {
                        break 'quiz;
                    }
                }
                Err(_) => break 'quiz,
            }
            let guess = match line.trim().parse::<u32>() {
                Ok(value) => value,
                Err(_) => continue,
            };
            if guess == a * b {
                correct += 1;
            }
            answered += 1;
            break;
        }
    }

    (correct, answered)
}
