use x09_1_lcg_step::{next_lcg_state, roll_die};

#[test]
fn lcg_step_wraps_without_panicking_and_is_deterministic() {
    let a = next_lcg_state(42);
    let b = next_lcg_state(42);
    assert_eq!(a, b, "same seed must always yield the same next state");
    assert_ne!(a, 42, "next_lcg_state should advance the state");

    // Must not panic even at u64::MAX because of wrapping_mul / wrapping_add.
    let from_max = next_lcg_state(u64::MAX);
    assert_eq!(
        from_max,
        u64::MAX
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407),
        "did you use wrapping_mul and wrapping_add with the stated constants?"
    );
}

#[test]
fn roll_die_stays_within_one_through_sides() {
    let mut state = 99_u64;
    let mut saw_min = false;
    let mut saw_max = false;
    for _ in 0..200 {
        let (next, roll) = roll_die(state, 6);
        assert_ne!(next, state, "roll_die must return the updated state");
        assert!(
            (1..=6).contains(&roll),
            "6-sided die roll {roll} is outside 1..=6"
        );
        if roll == 1 {
            saw_min = true;
        }
        if roll == 6 {
            saw_max = true;
        }
        state = next;
    }
    assert!(saw_min && saw_max, "expected rolls to span 1 through 6");
}
