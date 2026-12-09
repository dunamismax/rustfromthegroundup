use x09_2_grade_quiz::grade_quiz;

#[test]
fn grades_all_correct_and_mixed_quizzes() {
    let questions = [(4, 3), (5, 11), (6, 9), (12, 7), (10, 12)];
    assert_eq!(
        grade_quiz(questions, [12, 55, 54, 84, 120]),
        (5, String::from("[O O O O O]")),
        "all 5 correct answers should return (5, \"[O O O O O]\")"
    );
    assert_eq!(
        grade_quiz(questions, [12, 50, 54, 80, 120]),
        (3, String::from("[O X O X O]")),
        "expected 3 correct and scoreboard \"[O X O X O]\""
    );
    assert_eq!(
        grade_quiz(questions, [0, 0, 0, 0, 0]),
        (0, String::from("[X X X X X]")),
        "all wrong answers should return (0, \"[X X X X X]\")"
    );
}
