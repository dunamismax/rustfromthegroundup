//! # Exercise 2: Grade Answers and Format a Scoreboard
//!
//! Implement `grade_quiz`: given five multiplication pairs `questions` and
//! five user `answers`, check each pair (`a * b == guess`), count how many are
//! correct, and build a scoreboard `String` like `"[O X O O X]"` (`'O'` for
//! correct, `'X'` for wrong). Return `(correct_count, scoreboard)`.

pub fn grade_quiz(questions: [(u32, u32); 5], answers: [u32; 5]) -> (usize, String) {
    let mut correct: usize = 0;
    let mut board = String::from("[");
    let mut idx: usize = 0;

    while idx < questions.len() {
        if idx > 0 {
            board.push(' ');
        }
        let (a, b) = questions[idx];
        if answers[idx] == a * b {
            correct += 1;
            board.push('O');
        } else {
            board.push('X');
        }
        idx += 1;
    }

    board.push(']');
    (correct, board)
}
