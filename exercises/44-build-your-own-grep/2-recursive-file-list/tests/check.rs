use std::env;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use x44_2_recursive_file_list::collect_files;

fn fresh_temp_dir(tag: &str) -> std::path::PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("x44-2-{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn walks_nested_directories_sorted_and_rejects_dir_without_recursive() {
    let dir = fresh_temp_dir("walk");
    let sub = dir.join("sub");
    fs::create_dir_all(&sub).expect("create sub");
    let b = dir.join("b.txt");
    let a = sub.join("a.txt");
    fs::write(&b, "b").expect("write b");
    fs::write(&a, "a").expect("write a");

    assert_eq!(
        collect_files(&b, false).expect("single file"),
        vec![b.clone()]
    );
    assert!(
        collect_files(&dir, false).is_err(),
        "directory without recursive=true must return Err"
    );

    let mut expected = vec![b, a];
    expected.sort();
    assert_eq!(collect_files(&dir, true).expect("recursive walk"), expected);

    let _ = fs::remove_dir_all(&dir);
}
