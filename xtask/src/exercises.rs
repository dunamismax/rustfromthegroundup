//! Exercise checker (`check-exercises`) and Markdown renderer for the separate
//! `exercises/` workspace and `solutions/` directory (AGENTS.md, section 11).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::compile_fail::check_rustc_error_code;
use crate::process::{TempDir, copy_dir_recursive, normalize_newlines, run_capture};

#[derive(Debug, Clone)]
pub struct ExerciseInfo {
    pub lesson_slug: String,
    pub dir_name: String,
    pub package_name: String,
    pub exercise_dir: PathBuf,
    pub solution_path: PathBuf,
    pub compile_fail_code: Option<String>,
}

/// Detects a compile-fail error code inside an exercise directory name such as
/// `3-e0423-missing-bang` or `3-E0423-missing-bang` -> `Some("E0423")`.
pub fn parse_exercise_compile_fail_code(dir_name: &str) -> Option<String> {
    let (_, rest) = dir_name.split_once('-')?;
    let bytes = rest.as_bytes();
    if bytes.len() < 6 {
        return None;
    }
    if !matches!(bytes[0], b'e' | b'E') || bytes[5] != b'-' {
        return None;
    }
    if !bytes[1..5].iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(format!("E{}", &rest[1..5]))
}

/// Extracts `(title, body)` from the leading `//!` inner doc comments of a
/// starter `src/lib.rs`. The first doc line must be `//! # Exercise M: ...`.
pub fn extract_starter_statement(src: &str) -> Result<(String, String), String> {
    let normalized = normalize_newlines(src);
    let mut doc_lines = Vec::new();
    for line in normalized.lines() {
        if let Some(rest) = line.strip_prefix("//!") {
            let content = rest.strip_prefix(' ').unwrap_or(rest);
            doc_lines.push(content.trim_end());
        } else if !(line.trim().is_empty() && doc_lines.is_empty()) {
            break;
        }
    }

    let first = doc_lines.first().ok_or_else(|| {
        "starter src/lib.rs is missing leading `//!` exercise statement".to_string()
    })?;
    let title = first
        .strip_prefix("# ")
        .ok_or_else(|| {
            format!("first doc line of starter must start with `//! # Exercise ...`, got `{first}`")
        })?
        .trim()
        .to_string();

    let body = doc_lines[1..].join("\n").trim().to_string();
    if body.is_empty() {
        return Err("starter src/lib.rs has an empty exercise statement body".to_string());
    }
    Ok((title, body))
}

/// Extracts `(heading, body)` for `<!-- course:exercise NN-slug/M-short-name -->`
/// from a chapter Markdown file.
pub fn extract_chapter_exercise_statement(
    chapter_md: &str,
    exercise_ref: &str,
) -> Result<(String, String), String> {
    let normalized = normalize_newlines(chapter_md);
    let marker = format!("<!-- course:exercise {exercise_ref} -->");
    let lines: Vec<&str> = normalized.lines().collect();

    let marker_idx = lines
        .iter()
        .position(|line| line.trim() == marker)
        .ok_or_else(|| format!("chapter is missing marker `{marker}`"))?;

    let mut heading_idx = None;
    for i in (0..marker_idx).rev() {
        if lines[i].starts_with("### ") {
            heading_idx = Some(i);
            break;
        }
        if lines[i].starts_with("## ") || lines[i].trim().starts_with("<!-- course:exercise ") {
            break;
        }
    }

    let h_idx = heading_idx.ok_or_else(|| {
        format!("no `### ` exercise heading immediately preceding `{marker}` in chapter")
    })?;
    let heading = lines[h_idx]
        .strip_prefix("### ")
        .unwrap_or(lines[h_idx])
        .trim()
        .to_string();
    let body = lines[h_idx + 1..marker_idx]
        .iter()
        .map(|l| l.trim_end())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();

    Ok((heading, body))
}

pub fn discover_exercises(root: &Path) -> Result<Vec<ExerciseInfo>, String> {
    let lessons_dir = root.join("lessons");
    let mut lesson_slugs = BTreeSet::new();
    if lessons_dir.is_dir() {
        for entry in fs::read_dir(&lessons_dir)
            .map_err(|e| format!("failed to read {}: {e}", lessons_dir.display()))?
            .filter_map(Result::ok)
        {
            if entry.path().is_dir()
                && let Some(name) = entry.file_name().to_str()
            {
                lesson_slugs.insert(name.to_string());
            }
        }
    }

    let exercises_root = root.join("exercises");
    let solutions_root = root.join("solutions");

    // Check for orphan lesson directories in exercises/ or solutions/.
    for (label, dir) in [
        ("exercises", &exercises_root),
        ("solutions", &solutions_root),
    ] {
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(dir)
            .map_err(|e| format!("failed to read {}: {e}", dir.display()))?
            .filter_map(Result::ok)
        {
            let p = entry.path();
            if p.is_dir()
                && let Some(name) = entry.file_name().to_str()
                && name != "target"
                && !lesson_slugs.contains(name)
            {
                return Err(format!(
                    "orphan directory '{label}/{name}' has no matching lesson in lessons/"
                ));
            }
        }
    }

    let mut result = Vec::new();
    for slug in &lesson_slugs {
        let lesson_num = &slug[..2];
        let ex_lesson_dir = exercises_root.join(slug);
        if !ex_lesson_dir.is_dir() {
            return Err(format!(
                "lesson '{slug}' is missing exercises directory '{}'",
                ex_lesson_dir.display()
            ));
        }

        let mut dirs: Vec<PathBuf> = fs::read_dir(&ex_lesson_dir)
            .map_err(|e| format!("failed to read {}: {e}", ex_lesson_dir.display()))?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();

        if dirs.len() != 3 {
            return Err(format!(
                "lesson '{slug}' must have exactly 3 exercises (BUILD.md, D-8), found {}",
                dirs.len()
            ));
        }

        let mut expected_solutions = BTreeSet::new();
        for (idx, ex_dir) in dirs.iter().enumerate() {
            let dir_name = ex_dir
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| format!("non-UTF-8 exercise dir: {}", ex_dir.display()))?
                .to_string();
            let expected_prefix = format!("{}-", idx + 1);
            if !dir_name.starts_with(&expected_prefix) {
                return Err(format!(
                    "exercise '{}' must be numbered with prefix '{expected_prefix}'",
                    ex_dir.display()
                ));
            }

            let package_name = format!("x{lesson_num}-{dir_name}");
            let solution_path = solutions_root.join(slug).join(format!("{dir_name}.rs"));
            if !solution_path.is_file() {
                return Err(format!(
                    "missing solution file '{}' for exercise '{slug}/{dir_name}'",
                    solution_path.display()
                ));
            }
            expected_solutions.insert(format!("{dir_name}.rs"));

            let compile_fail_code = parse_exercise_compile_fail_code(&dir_name);
            result.push(ExerciseInfo {
                lesson_slug: slug.clone(),
                dir_name,
                package_name,
                exercise_dir: ex_dir.clone(),
                solution_path,
                compile_fail_code,
            });
        }

        // Check for orphan solution files in solutions/NN-slug/.
        let sol_lesson_dir = solutions_root.join(slug);
        if sol_lesson_dir.is_dir() {
            for entry in fs::read_dir(&sol_lesson_dir)
                .map_err(|e| format!("failed to read {}: {e}", sol_lesson_dir.display()))?
                .filter_map(Result::ok)
            {
                if let Some(fname) = entry.file_name().to_str()
                    && !expected_solutions.contains(fname)
                {
                    return Err(format!(
                        "orphan solution file 'solutions/{slug}/{fname}' has no matching exercise"
                    ));
                }
            }
        }
    }

    Ok(result)
}

/// Checks one exercise:
/// - Package name in Cargo.toml matches `xNN-M-short-name`.
/// - Starter statement in `src/lib.rs` matches the chapter word for word (if `chapter_md` provided).
/// - Starter compiles & fails tests (or fails with `EXXXX` if a compile-fail exercise).
/// - Solution, copied over starter in a scratch workspace with the course lints,
///   passes `cargo clippy --all-targets -- -D warnings` and `cargo test`.
#[cfg(test)]
pub fn verify_exercise(
    exercises_workspace_toml: &str,
    ex: &ExerciseInfo,
    chapter_md: Option<&str>,
) -> Result<(), String> {
    verify_exercise_with_cache(exercises_workspace_toml, ex, chapter_md, None, None, None)
}

fn verify_exercise_with_cache(
    exercises_workspace_toml: &str,
    ex: &ExerciseInfo,
    chapter_md: Option<&str>,
    exercises_lockfile: Option<&Path>,
    starter_target_dir: Option<&Path>,
    solution_target_dir: Option<&Path>,
) -> Result<(), String> {
    let label = format!("{}/{}", ex.lesson_slug, ex.dir_name);

    // 1. Validate Cargo.toml package name.
    let manifest_path = ex.exercise_dir.join("Cargo.toml");
    let manifest_text = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("{label}: failed to read '{}': {e}", manifest_path.display()))?;
    let expected_name_line = format!("name = \"{}\"", ex.package_name);
    if !manifest_text
        .lines()
        .any(|l| l.trim() == expected_name_line)
    {
        return Err(format!(
            "{label}: '{}' must declare `{expected_name_line}`",
            manifest_path.display()
        ));
    }

    // 2. Validate starter statement matches the chapter word for word.
    let starter_lib = ex.exercise_dir.join("src/lib.rs");
    let starter_src = fs::read_to_string(&starter_lib)
        .map_err(|e| format!("{label}: failed to read '{}': {e}", starter_lib.display()))?;
    let (starter_title, starter_body) =
        extract_starter_statement(&starter_src).map_err(|e| format!("{label}: {e}"))?;

    if let Some(md) = chapter_md {
        let (chap_title, chap_body) =
            extract_chapter_exercise_statement(md, &label).map_err(|e| format!("{label}: {e}"))?;
        if chap_title != starter_title {
            return Err(format!(
                "{label}: exercise heading mismatch\nchapter: {chap_title:?}\nstarter: {starter_title:?}"
            ));
        }
        if chap_body != starter_body {
            return Err(format!(
                "{label}: exercise statement does not match chapter word for word\nchapter:\n{chap_body}\n---\nstarter:\n{starter_body}"
            ));
        }
    }

    // Build an isolated scratch workspace so starter and solution checks never
    // mutate the checkout and inherit the exact same [workspace.package] and
    // [workspace.lints] tables from exercises/Cargo.toml.
    let scratch_ws_toml = rewrite_scratch_workspace_toml(exercises_workspace_toml);

    // 3. Verify the starter behaves as expected.
    if let Some(code) = &ex.compile_fail_code {
        let tests_dir = ex.exercise_dir.join("tests");
        if tests_dir.exists() {
            return Err(format!(
                "{label}: compile-fail exercise must be a test-free package (remove '{}')",
                tests_dir.display()
            ));
        }
        check_rustc_error_code(&starter_lib, "lib", code)
            .map_err(|e| format!("{label} starter: {e}"))?;
    } else {
        let tests_check = ex.exercise_dir.join("tests/check.rs");
        if !tests_check.is_file() {
            return Err(format!("{label}: missing '{}'", tests_check.display()));
        }

        let starter_tmp = TempDir::new("ex-starter")?;
        let pkg_dst = starter_tmp.path().join("pkg");
        fs::write(starter_tmp.path().join("Cargo.toml"), &scratch_ws_toml)
            .map_err(|e| format!("{label}: failed to write scratch workspace Cargo.toml: {e}"))?;
        if let Some(lockfile) = exercises_lockfile {
            fs::copy(lockfile, starter_tmp.path().join("Cargo.lock"))
                .map_err(|e| format!("{label}: failed to copy exercises Cargo.lock: {e}"))?;
        }
        copy_dir_recursive(&ex.exercise_dir, &pkg_dst)?;

        let starter_target_str = starter_target_dir.map(|p| p.to_string_lossy().into_owned());
        let mut compile_args = vec!["test", "--no-run", "-p", &ex.package_name];
        if exercises_lockfile.is_some() {
            compile_args.push("--offline");
        }
        if let Some(ref td) = starter_target_str {
            compile_args.push("--target-dir");
            compile_args.push(td);
        }
        let compiled = run_capture("cargo", &compile_args, starter_tmp.path())?;
        if !compiled.status.success() {
            return Err(format!(
                "{label}: starter failed to compile (starters must compile cleanly):\n{}",
                String::from_utf8_lossy(&compiled.stderr)
            ));
        }

        let mut test_args = vec!["test", "-p", &ex.package_name];
        if exercises_lockfile.is_some() {
            test_args.push("--offline");
        }
        if let Some(ref td) = starter_target_str {
            test_args.push("--target-dir");
            test_args.push(td);
        }
        let tested = run_capture("cargo", &test_args, starter_tmp.path())?;
        if tested.status.success() {
            return Err(format!(
                "{label}: starter ALREADY passes its tests (a starter must fail before the learner solves it)"
            ));
        }
    }

    // 4. Verify the worked solution passes Clippy (-D warnings) and tests.
    let sol_tmp = TempDir::new("ex-solution")?;
    let pkg_dst = sol_tmp.path().join("pkg");
    fs::write(sol_tmp.path().join("Cargo.toml"), &scratch_ws_toml)
        .map_err(|e| format!("{label}: failed to write solution scratch Cargo.toml: {e}"))?;
    if let Some(lockfile) = exercises_lockfile {
        fs::copy(lockfile, sol_tmp.path().join("Cargo.lock"))
            .map_err(|e| format!("{label}: failed to copy exercises Cargo.lock: {e}"))?;
    }
    copy_dir_recursive(&ex.exercise_dir, &pkg_dst)?;
    fs::copy(&ex.solution_path, pkg_dst.join("src/lib.rs")).map_err(|e| {
        format!(
            "{label}: failed to copy solution '{}': {e}",
            ex.solution_path.display()
        )
    })?;

    let solution_target_str = solution_target_dir.map(|p| p.to_string_lossy().into_owned());
    let mut clippy_args = vec!["clippy", "--all-targets", "-p", &ex.package_name];
    if exercises_lockfile.is_some() {
        clippy_args.push("--offline");
    }
    if let Some(ref td) = solution_target_str {
        clippy_args.push("--target-dir");
        clippy_args.push(td);
    }
    clippy_args.extend(["--", "-D", "warnings"]);
    let clippy = run_capture("cargo", &clippy_args, sol_tmp.path())?;
    if !clippy.status.success() {
        return Err(format!(
            "{label}: solution failed `cargo clippy --all-targets -- -D warnings`:\n{}",
            String::from_utf8_lossy(&clippy.stderr)
        ));
    }

    let mut sol_test_args = vec!["test", "-p", &ex.package_name];
    if exercises_lockfile.is_some() {
        sol_test_args.push("--offline");
    }
    if let Some(ref td) = solution_target_str {
        sol_test_args.push("--target-dir");
        sol_test_args.push(td);
    }
    let test = run_capture("cargo", &sol_test_args, sol_tmp.path())?;
    if !test.status.success() {
        return Err(format!(
            "{label}: solution failed `cargo test`:\n{}\n{}",
            String::from_utf8_lossy(&test.stdout),
            String::from_utf8_lossy(&test.stderr)
        ));
    }

    Ok(())
}

fn rewrite_scratch_workspace_toml(exercises_ws_toml: &str) -> String {
    let mut out = String::new();
    let mut in_workspace = false;
    let mut replaced_members = false;
    for line in normalize_newlines(exercises_ws_toml).lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_workspace = trimmed == "[workspace]";
        }
        if in_workspace && trimmed.starts_with("members") {
            out.push_str("members = [\"pkg\"]\n");
            replaced_members = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    if !replaced_members {
        out = format!("[workspace]\nmembers = [\"pkg\"]\nresolver = \"3\"\n\n{out}");
    }
    out
}

pub fn check_all(root: &Path) -> Result<(), String> {
    let exercises = discover_exercises(root)?;
    if exercises.is_empty() {
        println!("check-exercises: OK (0 exercises)");
        return Ok(());
    }

    let ex_ws_path = root.join("exercises/Cargo.toml");
    let ex_ws_toml = fs::read_to_string(&ex_ws_path)
        .map_err(|e| format!("failed to read '{}': {e}", ex_ws_path.display()))?;
    let ex_lock_path = root.join("exercises/Cargo.lock");
    let lockfile = ex_lock_path.is_file().then_some(ex_lock_path.as_path());
    if lockfile.is_some() {
        let fetched = run_capture("cargo", &["fetch", "--locked"], &root.join("exercises"))?;
        if !fetched.status.success() {
            return Err(format!(
                "failed to fetch exercises dependencies:\n{}",
                String::from_utf8_lossy(&fetched.stderr)
            ));
        }
    }

    // Keep starter and solution target dirs strictly separate so a solution
    // build can never collide with a starter binary's mtime fingerprint, while
    // reusing compiled external dependencies across distinct exercise packages.
    let starter_target = TempDir::new("ex-starter-target")?;
    let solution_target = TempDir::new("ex-solution-target")?;

    for ex in &exercises {
        let chapter_path = root
            .join("src/chapters")
            .join(format!("{}.md", ex.lesson_slug));
        let chapter_md = fs::read_to_string(&chapter_path)
            .map_err(|e| format!("failed to read chapter '{}': {e}", chapter_path.display()))?;
        verify_exercise_with_cache(
            &ex_ws_toml,
            ex,
            Some(&chapter_md),
            lockfile,
            Some(starter_target.path()),
            Some(solution_target.path()),
        )?;
    }

    println!(
        "check-exercises: OK ({} exercise(s) verified, both starters and solutions)",
        exercises.len()
    );
    Ok(())
}

/// Renders the command block and collapsible worked solution for an exercise
/// marker `<!-- course:exercise NN-slug/M-short-name -->` inside mdBook.
pub fn render_exercise_markdown(root: &Path, exercise_ref: &str) -> Result<String, String> {
    let (slug, dir_name) = exercise_ref.split_once('/').ok_or_else(|| {
        format!("invalid exercise marker '{exercise_ref}': expected 'NN-slug/M-short-name'")
    })?;
    if slug.len() < 4 {
        return Err(format!(
            "invalid lesson slug in exercise marker '{exercise_ref}'"
        ));
    }
    let lesson_num = &slug[..2];
    let pkg_name = format!("x{lesson_num}-{dir_name}");
    let starter_rel = format!("exercises/{slug}/{dir_name}/src/lib.rs");
    let solution_rel = format!("solutions/{slug}/{dir_name}.rs");
    let solution_path = root.join(&solution_rel);
    let solution_code = normalize_newlines(
        &fs::read_to_string(&solution_path)
            .map_err(|e| format!("failed to read solution '{}': {e}", solution_path.display()))?,
    );

    let compile_fail = parse_exercise_compile_fail_code(dir_name);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Edit `{starter_rel}`, then check your work from `exercises/`:"
    );
    out.push_str("\n```sh\n");
    out.push_str("cd exercises\n");
    if let Some(code) = compile_fail {
        let _ = writeln!(out, "cargo check -p {pkg_name}");
        out.push_str("```\n\n");
        let _ = writeln!(
            out,
            "At first this fails with `{code}`. When your fix compiles cleanly with no warnings, you are done.\n"
        );
    } else {
        let _ = writeln!(out, "cargo test -p {pkg_name}");
        out.push_str("```\n\n");
    }

    out.push_str("<details>\n<summary>Worked solution</summary>\n\n");
    let _ = writeln!(out, "File: `{solution_rel}`\n");
    out.push_str("```rust,noplayground\n");
    out.push_str(solution_code.trim_end_matches('\n'));
    out.push_str("\n```\n\n</details>");

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_WS_TOML: &str = r#"
[workspace]
members = ["*/*"]
resolver = "3"

[workspace.package]
edition = "2024"
rust-version = "1.99"
license = "MIT"
publish = false

[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
"#;

    fn make_exercise_fixture(
        tmp: &Path,
        dir_name: &str,
        pkg_name: &str,
        starter_lib: &str,
        tests_check: Option<&str>,
        solution_lib: &str,
    ) -> ExerciseInfo {
        let ex_dir = tmp.join("exercises/01-hello-world").join(dir_name);
        fs::create_dir_all(ex_dir.join("src")).expect("mkdir src");
        fs::write(
            ex_dir.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{pkg_name}\"\nversion = \"0.1.0\"\nedition.workspace = true\nrust-version.workspace = true\nlicense.workspace = true\npublish.workspace = true\n\n[lints]\nworkspace = true\n"
            ),
        )
        .expect("write Cargo.toml");
        fs::write(ex_dir.join("src/lib.rs"), starter_lib).expect("write starter");
        if let Some(tests) = tests_check {
            fs::create_dir_all(ex_dir.join("tests")).expect("mkdir tests");
            fs::write(ex_dir.join("tests/check.rs"), tests).expect("write tests");
        }
        let sol_dir = tmp.join("solutions/01-hello-world");
        fs::create_dir_all(&sol_dir).expect("mkdir solutions");
        let sol_path = sol_dir.join(format!("{dir_name}.rs"));
        fs::write(&sol_path, solution_lib).expect("write solution");

        ExerciseInfo {
            lesson_slug: "01-hello-world".to_string(),
            dir_name: dir_name.to_string(),
            package_name: pkg_name.to_string(),
            exercise_dir: ex_dir,
            solution_path: sol_path,
            compile_fail_code: parse_exercise_compile_fail_code(dir_name),
        }
    }

    #[test]
    fn rejects_starter_that_already_passes_and_solution_that_fails() {
        let tmp = TempDir::new("ex-self-test").expect("temp dir");
        let chapter = "### Exercise 1: Greet\n\nReturn \"hi\".\n\n<!-- course:exercise 01-hello-world/1-greet -->\n";
        let tests = "use x01_1_greet::greet;\n#[test]\nfn ok() { assert_eq!(greet(), \"hi\"); }\n";

        // 1. Valid exercise passes.
        let good = make_exercise_fixture(
            tmp.path(),
            "1-greet",
            "x01-1-greet",
            "//! # Exercise 1: Greet\n//!\n//! Return \"hi\".\n\npub fn greet() -> &'static str {\n    todo!()\n}\n",
            Some(tests),
            "//! # Exercise 1: Greet\n//!\n//! Return \"hi\".\n\npub fn greet() -> &'static str {\n    \"hi\"\n}\n",
        );
        verify_exercise(TEST_WS_TOML, &good, Some(chapter)).expect("good exercise passes");

        // 2. Starter that already passes is rejected.
        let already_solved = make_exercise_fixture(
            tmp.path(),
            "1-greet",
            "x01-1-greet",
            "//! # Exercise 1: Greet\n//!\n//! Return \"hi\".\n\npub fn greet() -> &'static str {\n    \"hi\"\n}\n",
            Some(tests),
            "//! # Exercise 1: Greet\n//!\n//! Return \"hi\".\n\npub fn greet() -> &'static str {\n    \"hi\"\n}\n",
        );
        let err = verify_exercise(TEST_WS_TOML, &already_solved, Some(chapter))
            .expect_err("already-passing starter must fail");
        assert!(err.contains("ALREADY passes"), "unexpected error: {err}");

        // 3. Solution that fails tests is rejected.
        let broken_sol = make_exercise_fixture(
            tmp.path(),
            "1-greet",
            "x01-1-greet",
            "//! # Exercise 1: Greet\n//!\n//! Return \"hi\".\n\npub fn greet() -> &'static str {\n    todo!()\n}\n",
            Some(tests),
            "//! # Exercise 1: Greet\n//!\n//! Return \"hi\".\n\npub fn greet() -> &'static str {\n    \"wrong\"\n}\n",
        );
        let err = verify_exercise(TEST_WS_TOML, &broken_sol, Some(chapter))
            .expect_err("failing solution must fail");
        assert!(
            err.contains("solution failed `cargo test`"),
            "unexpected error: {err}"
        );

        // 4. Solution with a Clippy warning is rejected.
        let linty_sol = make_exercise_fixture(
            tmp.path(),
            "1-greet",
            "x01-1-greet",
            "//! # Exercise 1: Greet\n//!\n//! Return \"hi\".\n\npub fn greet() -> &'static str {\n    todo!()\n}\n",
            Some(tests),
            "//! # Exercise 1: Greet\n//!\n//! Return \"hi\".\n\npub fn greet() -> &'static str {\n    return \"hi\";\n}\n",
        );
        let err = verify_exercise(TEST_WS_TOML, &linty_sol, Some(chapter))
            .expect_err("linty solution must fail clippy");
        assert!(err.contains("cargo clippy"), "unexpected error: {err}");

        // 5. Statement mismatch between chapter and starter is rejected.
        let wrong_chapter = "### Exercise 1: Greet\n\nReturn \"hello\".\n\n<!-- course:exercise 01-hello-world/1-greet -->\n";
        let err = verify_exercise(TEST_WS_TOML, &good, Some(wrong_chapter))
            .expect_err("statement mismatch must fail");
        assert!(
            err.contains("does not match chapter"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn verifies_compile_fail_exercise() {
        let tmp = TempDir::new("ex-cf-self-test").expect("temp dir");
        let chapter = "### Exercise 3: Fix Macro\n\nAdd the missing `!`.\n\n<!-- course:exercise 01-hello-world/3-e0423-fix-macro -->\n";
        let ex = make_exercise_fixture(
            tmp.path(),
            "3-e0423-fix-macro",
            "x01-3-e0423-fix-macro",
            "//! # Exercise 3: Fix Macro\n//!\n//! Add the missing `!`.\n\npub fn say_hi() {\n    println(\"hi\");\n}\n",
            None,
            "//! # Exercise 3: Fix Macro\n//!\n//! Add the missing `!`.\n\npub fn say_hi() {\n    println!(\"hi\");\n}\n",
        );
        verify_exercise(TEST_WS_TOML, &ex, Some(chapter))
            .expect("valid compile-fail exercise passes");
    }

    #[test]
    fn exercises_workspace_ignores_target_directory() {
        let tmp = TempDir::new("ex-target-glob").expect("temp dir");
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root");
        let real_ws = fs::read_to_string(root.join("exercises/Cargo.toml"))
            .expect("read real exercises/Cargo.toml");
        fs::write(tmp.path().join("Cargo.toml"), real_ws).expect("write Cargo.toml");
        // Create one valid exercise package and a simulated `target/debug` build dir.
        let pkg = tmp.path().join("01-hello-world/1-sample");
        fs::create_dir_all(pkg.join("src")).expect("mkdir pkg");
        fs::write(
            pkg.join("Cargo.toml"),
            "[package]\nname = \"x01-1-sample\"\nversion = \"0.1.0\"\nedition.workspace = true\n",
        )
        .expect("write pkg manifest");
        fs::write(pkg.join("src/lib.rs"), "pub fn ok() {}\n").expect("write lib.rs");
        fs::create_dir_all(tmp.path().join("target/debug")).expect("mkdir target/debug");

        let out = run_capture(
            "cargo",
            &["metadata", "--format-version", "1", "--no-deps"],
            tmp.path(),
        )
        .expect("run cargo metadata");
        assert!(
            out.status.success(),
            "exercises/Cargo.toml must not match target/debug:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
