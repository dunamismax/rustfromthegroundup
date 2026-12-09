//! End-to-end integration tests for Lesson 46 (`l46-todo-app`).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use clap::Parser;
use l46_todo_app::{Cli, execute};

struct TempDirGuard(PathBuf);

impl TempDirGuard {
    fn create(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = env::temp_dir().join(format!("l46-it-{tag}-{}-{id}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        Self(dir)
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_cmd(file: &std::path::Path, extra: &[&str]) -> anyhow::Result<String> {
    let file_str = file.to_string_lossy().into_owned();
    let mut argv = vec!["todo", "--file", &file_str];
    argv.extend_from_slice(extra);
    let cli = Cli::try_parse_from(argv)?;
    let mut out = Vec::new();
    execute(&cli, &mut out)?;
    Ok(String::from_utf8(out)?)
}

#[test]
fn full_add_list_done_clear_remove_workflow_persists_json() -> anyhow::Result<()> {
    let guard = TempDirGuard::create("workflow");
    let db = guard.0.join("nested").join("tasks.json");

    // Empty store starts cleanly even before file exists.
    assert_eq!(run_cmd(&db, &["list"])?, "No tasks found.\n");

    let added1 = run_cmd(&db, &["add", "--priority", "high", "Write tests"])?;
    assert!(added1.contains("Added: [ ] #1 (high) Write tests"));

    let added2 = run_cmd(&db, &["add", "Ship release"])?;
    assert!(added2.contains("Added: [ ] #2 (normal) Ship release"));

    let done1 = run_cmd(&db, &["done", "1"])?;
    assert!(done1.contains("Completed: [x] #1 (high) Write tests"));

    let pending = run_cmd(&db, &["list", "--pending"])?;
    assert!(!pending.contains("#1"));
    assert!(pending.contains("#2 (normal) Ship release"));

    let cleared = run_cmd(&db, &["clear-done"])?;
    assert_eq!(cleared, "Cleared 1 completed task(s).\n");

    let removed = run_cmd(&db, &["remove", "2"])?;
    assert!(removed.contains("Removed: [ ] #2 (normal) Ship release"));

    assert_eq!(run_cmd(&db, &["list"])?, "No tasks found.\n");
    Ok(())
}

#[test]
fn error_paths_report_clean_messages_without_panicking() {
    let guard = TempDirGuard::create("errors");
    let db = guard.0.join("tasks.json");

    let empty = run_cmd(&db, &["add", "   "]).expect_err("blank title must fail");
    assert!(empty.to_string().contains("cannot be empty"));

    let missing = run_cmd(&db, &["done", "42"]).expect_err("missing ID must fail");
    assert!(missing.to_string().contains("#42 not found"));

    fs::write(&db, "{ broken json").expect("write broken json");
    let corrupt = run_cmd(&db, &["list"]).expect_err("corrupt JSON must fail");
    assert!(format!("{corrupt:#}").contains("failed to parse tasks JSON"));
}
