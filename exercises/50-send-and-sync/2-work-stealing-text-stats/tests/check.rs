use x50_2_work_stealing_text_stats::{TextStats, analyze_texts_parallel};

#[test]
fn empty_slice_returns_empty() {
    assert_eq!(
        analyze_texts_parallel(&[], 4),
        Vec::new(),
        "empty input should return empty Vec without panicking"
    );
}

#[test]
fn analyzes_texts_and_returns_results_sorted_by_index() {
    let docs = [
        "hello rust\nsecond line",
        "",
        "one two three four",
        "a\nb\nc\n",
    ];
    let stats = analyze_texts_parallel(&docs, 3);
    assert_eq!(
        stats,
        vec![
            TextStats {
                index: 0,
                lines: 2,
                words: 4,
                bytes: docs[0].len(),
            },
            TextStats {
                index: 1,
                lines: 0,
                words: 0,
                bytes: 0,
            },
            TextStats {
                index: 2,
                lines: 1,
                words: 4,
                bytes: docs[2].len(),
            },
            TextStats {
                index: 3,
                lines: 3,
                words: 3,
                bytes: docs[3].len(),
            },
        ],
        "expected per-document stats sorted by original index"
    );
}

#[test]
fn zero_workers_clamps_to_one() {
    let docs = ["alpha beta"];
    let stats = analyze_texts_parallel(&docs, 0);
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].words, 2);
}
