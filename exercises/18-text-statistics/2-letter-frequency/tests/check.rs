use x18_2_letter_frequency::{most_common_letter, tally_ascii_letters};

#[test]
fn tallies_ascii_letters_case_insensitively_and_breaks_ties_alphabetically() {
    let mut counts = [0_usize; 26];
    tally_ascii_letters("Banana! 123", &mut counts);
    assert_eq!(
        counts[0], 3,
        "expected 3 occurrences of 'a' in 'Banana! 123'"
    );
    assert_eq!(counts[1], 1, "expected 1 occurrence of 'b' (from 'B')");
    assert_eq!(counts[13], 2, "expected 2 occurrences of 'n'");
    assert_eq!(
        most_common_letter(&counts),
        ('a', 3),
        "'a' should win with count 3"
    );

    let mut tie = [0_usize; 26];
    tally_ascii_letters("zZ bB", &mut tie);
    assert_eq!(
        most_common_letter(&tie),
        ('b', 2),
        "on a 2-vs-2 tie between 'b' and 'z', 'b' should win alphabetically"
    );
}

#[test]
fn returns_space_and_zero_when_no_letters_exist() {
    let mut counts = [0_usize; 26];
    tally_ascii_letters("12345 !@#", &mut counts);
    assert_eq!(
        most_common_letter(&counts),
        (' ', 0),
        "expected (' ', 0) when there are no ASCII letters"
    );
}
