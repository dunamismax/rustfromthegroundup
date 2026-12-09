use std::env;
use std::fs;
use std::io::ErrorKind;
use std::sync::atomic::{AtomicU64, Ordering};
use x42_2_buffered_line_filter::copy_non_empty_lines;

fn fresh_temp_dir(tag: &str) -> std::path::PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("x42-2-{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn copies_only_non_empty_trimmed_lines_across_lf_and_crlf() {
    let dir = fresh_temp_dir("copy");
    let src = dir.join("in.txt");
    let dst = dir.join("out.txt");
    fs::write(&src, "  alpha \r\n\r\n   \n beta\r\ngamma\n").expect("write input");

    let count = copy_non_empty_lines(&src, &dst).expect("copy succeeds");
    assert_eq!(count, 3, "expected 3 non-empty lines copied");

    let actual = fs::read_to_string(&dst).expect("read output");
    assert_eq!(actual, "alpha\nbeta\ngamma\n");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_source_returns_not_found_error() {
    let dir = fresh_temp_dir("missing");
    let src = dir.join("nope.txt");
    let dst = dir.join("out.txt");

    let err = copy_non_empty_lines(&src, &dst).expect_err("missing source must fail");
    assert_eq!(err.kind(), ErrorKind::NotFound);

    let _ = fs::remove_dir_all(&dir);
}
