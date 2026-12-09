use std::env;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use x42_3_safe_file_stats::count_lines_and_chars;

fn fresh_temp_dir(tag: &str) -> std::path::PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("x42-3-{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn counts_lines_and_chars_identically_for_lf_and_crlf() {
    let dir = fresh_temp_dir("counts");
    let lf = dir.join("lf.txt");
    let crlf = dir.join("crlf.txt");
    fs::write(&lf, "abc\nde\n").expect("write lf");
    fs::write(&crlf, "abc\r\nde\r\n").expect("write crlf");

    assert_eq!(count_lines_and_chars(&lf), Ok((2, 5)));
    assert_eq!(
        count_lines_and_chars(&crlf),
        Ok((2, 5)),
        "LF and CRLF files with the same text must produce identical counts"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_file_error_names_the_path() {
    let dir = fresh_temp_dir("missing");
    let missing = dir.join("absent.log");
    let err = count_lines_and_chars(&missing).expect_err("missing file must fail");
    assert!(
        err.contains("absent.log"),
        "error should include the failing path, got: {err}"
    );
    let _ = fs::remove_dir_all(&dir);
}
