use proptest::prelude::*;
use x63_1_rle_roundtrip::{rle_decode, rle_encode};

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn rle_round_trips_for_any_byte_slice(data in prop::collection::vec(any::<u8>(), 0..64)) {
        let encoded = rle_encode(&data);
        for &(_, count) in &encoded {
            prop_assert!(count >= 1, "every run count must be at least 1");
        }
        for pair in encoded.windows(2) {
            prop_assert_ne!(
                pair[0].0,
                pair[1].0,
                "adjacent runs must merge identical bytes"
            );
        }
        prop_assert_eq!(rle_decode(&encoded), data);
    }
}

#[test]
fn handles_empty_and_single_run_examples() {
    assert_eq!(rle_encode(&[]), vec![]);
    assert_eq!(rle_decode(&[]), Vec::<u8>::new());
    assert_eq!(rle_encode(b"aaabbc"), vec![(b'a', 3), (b'b', 2), (b'c', 1)]);
}
