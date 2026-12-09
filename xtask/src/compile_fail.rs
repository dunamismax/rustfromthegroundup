//! Compiler-error example checker (`check-compile-fail`) and diagnostic capture
//! (`capture-errors`) for `lessons/*/compile_fail/EXXXX-*.rs`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::json::{self, JsonValue};
use crate::process::{TempDir, normalize_newlines, run_capture};

#[derive(Debug, Clone)]
pub struct CompileFailFile {
    pub lesson_slug: String,
    pub path: PathBuf,
    pub expected_code: String,
}

/// Extracts an `EXXXX` error code prefix from a filename stem like `E0423-missing-bang`.
pub fn parse_error_code_prefix(stem: &str) -> Option<String> {
    let bytes = stem.as_bytes();
    if bytes.len() < 6 {
        return None;
    }
    if bytes[0] != b'E' || bytes[5] != b'-' {
        return None;
    }
    if !bytes[1..5].iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(stem[..5].to_string())
}

/// Discovers all `lessons/*/compile_fail/*.rs` examples in deterministic order.
pub fn discover_compile_fail_files(root: &Path) -> Result<Vec<CompileFailFile>, String> {
    let lessons_dir = root.join("lessons");
    if !lessons_dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut lesson_dirs: Vec<PathBuf> = fs::read_dir(&lessons_dir)
        .map_err(|e| format!("failed to read {}: {e}", lessons_dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    lesson_dirs.sort();

    let mut files = Vec::new();
    for lesson_dir in lesson_dirs {
        let Some(slug) = lesson_dir.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let cf_dir = lesson_dir.join("compile_fail");
        if !cf_dir.is_dir() {
            continue;
        }
        let mut entries: Vec<PathBuf> = fs::read_dir(&cf_dir)
            .map_err(|e| format!("failed to read {}: {e}", cf_dir.display()))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect();
        entries.sort();

        for path in entries {
            let ext = path.extension().and_then(|e| e.to_str());
            if ext != Some("rs") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| format!("non-UTF-8 compile_fail file: {}", path.display()))?;
            let expected_code = parse_error_code_prefix(stem).ok_or_else(|| {
                format!(
                    "compile_fail file '{}' must start with EXXXX- (e.g. E0423-missing-bang.rs)",
                    path.display()
                )
            })?;
            files.push(CompileFailFile {
                lesson_slug: slug.to_string(),
                path,
                expected_code,
            });
        }
    }

    Ok(files)
}

/// Compiles `file` with `rustc --edition 2024 --error-format=json` and asserts
/// that compilation fails with `expected_code` as the first emitted error code.
pub fn check_rustc_error_code(
    file: &Path,
    crate_type: &str,
    expected_code: &str,
) -> Result<(), String> {
    let parent = file
        .parent()
        .ok_or_else(|| format!("file has no parent directory: {}", file.display()))?;
    let filename = file
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("non-UTF-8 file name: {}", file.display()))?;

    let tmp = TempDir::new("compile-fail")?;
    let out_path = tmp.path().join("artifact");
    let out_str = out_path.to_string_lossy().into_owned();

    let output = run_capture(
        "rustc",
        &[
            "--edition",
            "2024",
            "--crate-type",
            crate_type,
            "--error-format=json",
            "-o",
            &out_str,
            filename,
        ],
        parent,
    )?;

    if output.status.success() {
        return Err(format!(
            "expected compile failure {expected_code}, but '{}' compiled cleanly",
            file.display()
        ));
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    let mut first_error_code: Option<String> = None;
    let mut all_codes = Vec::new();

    for line in stderr.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || !trimmed.starts_with('{') {
            continue;
        }
        let Ok(doc) = json::parse(trimmed) else {
            continue;
        };
        let level = doc.get("level").and_then(JsonValue::as_str);
        if level != Some("error") {
            continue;
        }
        if let Some(code) = doc
            .get("code")
            .and_then(|c| c.get("code"))
            .and_then(JsonValue::as_str)
        {
            if first_error_code.is_none() {
                first_error_code = Some(code.to_string());
            }
            all_codes.push(code.to_string());
        }
    }

    match first_error_code {
        Some(actual) if actual == expected_code => Ok(()),
        Some(actual) => Err(format!(
            "'{}': expected first error code {expected_code}, got {actual} (all codes: {all_codes:?})",
            file.display()
        )),
        None => Err(format!(
            "'{}': compilation failed as expected, but rustc emitted no error code (expected {expected_code})",
            file.display()
        )),
    }
}

/// Captures the exact plain-text diagnostic rendered by the pinned `rustc`
/// toolchain, normalized to LF line endings and OS-independent relative paths.
pub fn capture_rustc_message(file: &Path) -> Result<String, String> {
    let parent = file
        .parent()
        .ok_or_else(|| format!("file has no parent directory: {}", file.display()))?;
    let filename = file
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("non-UTF-8 file name: {}", file.display()))?;

    let tmp = TempDir::new("capture-err")?;
    let out_path = tmp.path().join("artifact");
    let out_str = out_path.to_string_lossy().into_owned();

    let output = run_capture(
        "rustc",
        &[
            "--edition",
            "2024",
            "--crate-type",
            "bin",
            "--color=never",
            "-o",
            &out_str,
            filename,
        ],
        parent,
    )?;

    if output.status.success() {
        return Err(format!(
            "cannot capture error for '{}': it compiled without error",
            file.display()
        ));
    }

    let raw = normalize_newlines(&String::from_utf8_lossy(&output.stderr));
    let sysroot = rustc_sysroot()?;
    let mut text = normalize_captured_diagnostic(&raw, &sysroot);
    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

fn rustc_sysroot() -> Result<String, String> {
    let out = run_capture("rustc", &["--print", "sysroot"], Path::new("."))?;
    if !out.status.success() {
        return Err(format!(
            "`rustc --print sysroot` failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Strips machine-specific `rust-src` sysroot prefixes and normalizes Windows
/// backslashes on diagnostic location lines (`--> ...` and `::: ...`) so
/// captured messages are identical on Linux, macOS, and Windows and never leak
/// local usernames.
fn normalize_captured_diagnostic(raw: &str, sysroot: &str) -> String {
    let sysroot_slash = sysroot.replace('\\', "/");
    let sysroot_trimmed = sysroot_slash.trim_end_matches('/');
    let rust_src_prefix = format!("{sysroot_trimmed}/lib/rustlib/src/rust/");

    let mut out = String::with_capacity(raw.len());
    for line in raw.lines() {
        let split = line
            .split_once("--> ")
            .map(|(before, loc)| (before, "--> ", loc))
            .or_else(|| {
                line.split_once("::: ")
                    .map(|(before, loc)| (before, "::: ", loc))
            });
        if let Some((before, marker, loc)) = split {
            let loc_slash = loc.replace('\\', "/");
            let cleaned = if let Some(rest) = loc_slash.strip_prefix(&rust_src_prefix) {
                rest.to_string()
            } else if let Some(idx) = loc_slash.find("/lib/rustlib/src/rust/") {
                loc_slash[idx + "/lib/rustlib/src/rust/".len()..].to_string()
            } else if let Some(rest) = loc_slash.strip_prefix("/rustc/")
                && let Some((_, after_hash)) = rest.split_once('/')
            {
                after_hash.to_string()
            } else {
                loc_slash
            };
            out.push_str(before);
            out.push_str(marker);
            out.push_str(&cleaned);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

pub fn captured_txt_path(rs_path: &Path) -> PathBuf {
    rs_path.with_extension("txt")
}

pub fn check_all(root: &Path) -> Result<(), String> {
    let files = discover_compile_fail_files(root)?;
    for cf in &files {
        check_rustc_error_code(&cf.path, "bin", &cf.expected_code)?;
    }
    println!(
        "check-compile-fail: OK ({} example(s) verified)",
        files.len()
    );
    Ok(())
}

pub fn capture_all(root: &Path) -> Result<(), String> {
    let files = discover_compile_fail_files(root)?;
    for cf in &files {
        check_rustc_error_code(&cf.path, "bin", &cf.expected_code)?;
        let message = capture_rustc_message(&cf.path)?;
        let txt_path = captured_txt_path(&cf.path);
        fs::write(&txt_path, message)
            .map_err(|e| format!("failed to write {}: {e}", txt_path.display()))?;
    }
    println!("capture-errors: wrote {} captured message(s)", files.len());
    Ok(())
}

pub fn check_captured_fresh(root: &Path) -> Result<(), String> {
    let files = discover_compile_fail_files(root)?;
    let mut errors = Vec::new();

    for cf in &files {
        let txt_path = captured_txt_path(&cf.path);
        if !txt_path.is_file() {
            errors.push(format!(
                "missing captured error file '{}': run `cargo xtask capture-errors`",
                txt_path.display()
            ));
            continue;
        }
        let on_disk = normalize_newlines(
            &fs::read_to_string(&txt_path)
                .map_err(|e| format!("failed to read {}: {e}", txt_path.display()))?,
        );
        let fresh = capture_rustc_message(&cf.path)?;
        if on_disk != fresh {
            errors.push(format!(
                "stale captured error file '{}': run `cargo xtask capture-errors` to refresh it",
                txt_path.display()
            ));
        }
    }

    // Reject orphan .txt files in compile_fail/ directories without a matching .rs example.
    let lessons_dir = root.join("lessons");
    if lessons_dir.is_dir() {
        for entry in fs::read_dir(&lessons_dir)
            .map_err(|e| format!("failed to read {}: {e}", lessons_dir.display()))?
            .filter_map(Result::ok)
        {
            let cf_dir = entry.path().join("compile_fail");
            if !cf_dir.is_dir() {
                continue;
            }
            for item in fs::read_dir(&cf_dir)
                .map_err(|e| format!("failed to read {}: {e}", cf_dir.display()))?
                .filter_map(Result::ok)
            {
                let p = item.path();
                if p.extension().and_then(|e| e.to_str()) == Some("txt") {
                    let rs = p.with_extension("rs");
                    if !rs.is_file() {
                        errors.push(format!(
                            "orphan captured error file '{}' has no matching .rs file",
                            p.display()
                        ));
                    }
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_matching_error_code() {
        let tmp = TempDir::new("cf-ok").expect("temp dir");
        let file = tmp.path().join("E0423-missing-bang.rs");
        fs::write(&file, "fn main() {\n    println(\"hi\");\n}\n").expect("write");
        check_rustc_error_code(&file, "bin", "E0423").expect("should match E0423");
    }

    #[test]
    fn rejects_file_that_compiles_cleanly() {
        let tmp = TempDir::new("cf-compiles").expect("temp dir");
        let file = tmp.path().join("E0423-not-broken.rs");
        fs::write(&file, "fn main() {}\n").expect("write");
        let err = check_rustc_error_code(&file, "bin", "E0423")
            .expect_err("compiling file must fail check");
        assert!(err.contains("compiled cleanly"), "unexpected error: {err}");
    }

    #[test]
    fn rejects_file_with_different_error_code() {
        let tmp = TempDir::new("cf-wrong-code").expect("temp dir");
        let file = tmp.path().join("E0423-actually-e0384.rs");
        fs::write(
            &file,
            "fn main() {\n    let x = 1;\n    x = 2;\n    let _ = x;\n}\n",
        )
        .expect("write");
        let err = check_rustc_error_code(&file, "bin", "E0423")
            .expect_err("wrong error code must fail check");
        assert!(
            err.contains("E0423") && err.contains("E0384"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn normalizes_unix_and_windows_sysroot_paths_identically() {
        let mac = "    --> /Users/alice/.rustup/toolchains/1.99.1-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/str/mod.rs:2782:21\n   ::: /Users/alice/.rustup/toolchains/1.99.1-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/bstr/traits.rs:197:1\n";
        let win = "    --> C:\\Users\\runneradmin\\.rustup\\toolchains\\1.99.1-x86_64-pc-windows-msvc\\lib\\rustlib\\src\\rust\\library\\core\\src\\str\\mod.rs:2782:21\n   ::: C:\\Users\\runneradmin\\.rustup\\toolchains\\1.99.1-x86_64-pc-windows-msvc\\lib\\rustlib\\src\\rust\\library\\core\\src\\bstr\\traits.rs:197:1\n";
        let no_src = "    --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/str/mod.rs:2782:21\n   ::: /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/bstr/traits.rs:197:1\n";

        let expected = "    --> library/core/src/str/mod.rs:2782:21\n   ::: library/core/src/bstr/traits.rs:197:1\n";
        assert_eq!(
            normalize_captured_diagnostic(
                mac,
                "/Users/alice/.rustup/toolchains/1.99.1-aarch64-apple-darwin"
            ),
            expected
        );
        assert_eq!(
            normalize_captured_diagnostic(
                win,
                "C:\\Users\\runneradmin\\.rustup\\toolchains\\1.99.1-x86_64-pc-windows-msvc"
            ),
            expected
        );
        assert_eq!(normalize_captured_diagnostic(no_src, "/unused"), expected);
    }

    #[test]
    fn detects_stale_captured_message() {
        let tmp = TempDir::new("cf-stale").expect("temp dir");
        let cf_dir = tmp.path().join("lessons/01-hello-world/compile_fail");
        fs::create_dir_all(&cf_dir).expect("mkdir");
        let file = cf_dir.join("E0423-missing-bang.rs");
        fs::write(&file, "fn main() {\n    println(\"hi\");\n}\n").expect("write");

        capture_all(tmp.path()).expect("capture");
        check_captured_fresh(tmp.path()).expect("fresh capture must pass");

        let txt = captured_txt_path(&file);
        fs::write(&txt, "hand-edited message\n").expect("corrupt");
        let err = check_captured_fresh(tmp.path()).expect_err("stale capture must fail");
        assert!(
            err.contains("stale captured error file"),
            "unexpected error: {err}"
        );
    }
}
