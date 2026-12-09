use x14_2_array_slices::{clamp_slice, sum_slice};

#[test]
fn sums_slices_of_varying_lengths() {
    let a = [4, 6];
    let b = [10, 20, 30, 40];
    let empty: [i32; 0] = [];
    assert_eq!(sum_slice(&a), 10, "expected 4 + 6 = 10");
    assert_eq!(
        sum_slice(&b[1..3]),
        50,
        "sub-slice &b[1..3] is [20, 30] and should sum to 50"
    );
    assert_eq!(sum_slice(&empty), 0, "empty slice should sum to 0");
}

#[test]
fn clamps_only_the_passed_mutable_slice() {
    let mut data = [-50, -5, 10, 250, 500];
    clamp_slice(&mut data[1..4], 0, 100);
    assert_eq!(
        data,
        [-50, 0, 10, 100, 500],
        "only indices 1..4 should be clamped into [0, 100]; ends stay untouched"
    );
}
