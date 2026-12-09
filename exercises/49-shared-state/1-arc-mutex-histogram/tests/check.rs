use x49_1_arc_mutex_histogram::count_bytes_parallel;

#[test]
fn empty_chunks_produce_zeroed_histogram() {
    assert_eq!(
        count_bytes_parallel(Vec::new()),
        [0; 256],
        "expected all 256 byte counts to be zero when no chunks are given"
    );
}

#[test]
fn merges_byte_counts_across_multiple_threads() {
    let chunks = vec![b"aaab".to_vec(), b"bcc".to_vec(), vec![0_u8, 255_u8, b'a']];
    let counts = count_bytes_parallel(chunks);
    assert_eq!(
        counts[usize::from(b'a')],
        4,
        "expected 4 occurrences of 'a'"
    );
    assert_eq!(
        counts[usize::from(b'b')],
        2,
        "expected 2 occurrences of 'b'"
    );
    assert_eq!(
        counts[usize::from(b'c')],
        2,
        "expected 2 occurrences of 'c'"
    );
    assert_eq!(counts[0], 1, "expected 1 occurrence of byte 0");
    assert_eq!(counts[255], 1, "expected 1 occurrence of byte 255");
    assert_eq!(counts.iter().sum::<usize>(), 10);
}
