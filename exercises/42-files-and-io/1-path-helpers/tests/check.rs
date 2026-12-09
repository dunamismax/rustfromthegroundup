use std::path::{Path, PathBuf};
use x42_1_path_helpers::{backup_path, has_extension_ci};

#[test]
fn backup_path_appends_bak_preserving_parent_and_existing_extension() {
    let original = PathBuf::from("data").join("notes.txt");
    let expected = PathBuf::from("data").join("notes.txt.bak");
    assert_eq!(
        backup_path(&original),
        Some(expected),
        "expected '.bak' appended after '.txt' without replacing '.txt'"
    );

    let no_ext = Path::new("Makefile");
    assert_eq!(backup_path(no_ext), Some(PathBuf::from("Makefile.bak")));
    assert_eq!(backup_path(Path::new("")), None);
}

#[test]
fn extension_check_is_case_insensitive() {
    assert!(has_extension_ci(Path::new("report.TXT"), "txt"));
    assert!(has_extension_ci(Path::new("dir/archive.Tar.Gz"), "GZ"));
    assert!(!has_extension_ci(Path::new("Makefile"), "txt"));
    assert!(!has_extension_ci(Path::new("notes.md"), "txt"));
}
