use std::env;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use x43_3_json_file_store::{Note, load_notes_or_empty, save_notes};

fn fresh_temp_dir(tag: &str) -> std::path::PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("x43-3-{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn missing_file_returns_empty_vec_and_saved_file_round_trips() {
    let dir = fresh_temp_dir("store");
    let path = dir.join("notes.json");

    assert_eq!(
        load_notes_or_empty(&path).expect("missing file returns empty"),
        Vec::<Note>::new()
    );

    let notes = vec![
        Note {
            id: 1,
            body: String::from("Learn serde"),
        },
        Note {
            id: 2,
            body: String::from("Flush BufWriter"),
        },
    ];
    save_notes(&path, &notes).expect("save succeeds");
    assert_eq!(load_notes_or_empty(&path).expect("load succeeds"), notes);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn corrupted_json_returns_error_instead_of_empty() {
    let dir = fresh_temp_dir("bad");
    let path = dir.join("corrupt.json");
    fs::write(&path, "[{\"id\": \"not-a-number\"}]").expect("write bad json");

    let err = load_notes_or_empty(&path).expect_err("corrupted JSON must return Err");
    assert!(
        format!("{err:#}").contains("corrupt.json"),
        "error should include file path context, got: {err:#}"
    );

    let _ = fs::remove_dir_all(&dir);
}
