//! Course build and verification CLI (`cargo xtask <command>`).
//!
//! Run `cargo xtask verify` to execute the full local and CI gate.

mod book;
mod compile_fail;
mod exercises;
mod json;
mod process;
mod quizzes;
mod run;
mod toml_mini;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::process::run_status;

fn main() -> ExitCode {
    if let Err(err) = try_main() {
        eprintln!("xtask error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn try_main() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = workspace_root()?;

    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return Err("missing subcommand".to_string());
    };

    match cmd {
        "verify" => run_verify(&root, &args[1..]),
        "check-compile-fail" => compile_fail::check_all(&root),
        "capture-errors" => compile_fail::capture_all(&root),
        "check-exercises" => exercises::check_all(&root),
        "check-quizzes" => quizzes::check_all(&root),
        "check-run" => run::check_all(&root),
        "check-book" => book::check_all(&root),
        "mdbook-preprocess" => book::run_preprocessor(&args[1..], &root),
        "check-miri" => run_miri(&root, &args[1..]),
        "fuzz" => run_fuzz(&root, &args[1..]),
        "site-verify" => run_site_verify(&root),
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("unknown subcommand '{other}'"))
        }
    }
}

fn workspace_root() -> Result<PathBuf, String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "xtask manifest has no parent workspace directory".to_string())
}

fn print_usage() {
    eprintln!(
        "Usage: cargo xtask <command>

Commands:
  verify              Run every course check in order (same gate as CI)
  check-compile-fail  Verify every compile_fail/EXXXX-*.rs fails with EXXXX
  capture-errors      Recapture plain-text rustc output for compile_fail examples
  check-exercises     Verify starters fail tests, solutions pass Clippy + tests, statements match
  check-quizzes       Compile and run every quiz snippet and verify its answer key
  check-run           Build and run every lesson binary against [package.metadata.course] cases
  check-book          Check slugs, includes, captures, mdbook build, and internal HTML links
  mdbook-preprocess   mdBook 0.5 preprocessor (invoked automatically by mdbook build)
  check-miri          Run Miri on every lesson that overrides unsafe_code (needs nightly)
  fuzz <target>       Run a lesson cargo-fuzz target for fixed runs (needs nightly + cargo-fuzz)
  site-verify         Run site/ install, check, lint, test, and build (Phase W)"
    );
}

fn run_verify(root: &Path, extra_args: &[String]) -> Result<(), String> {
    let skip_site = match extra_args {
        [] => false,
        [flag] if flag == "--skip-site" => true,
        other => {
            return Err(format!(
                "unexpected arguments to verify: {other:?} (supported: --skip-site)"
            ));
        }
    };
    let run_site = !skip_site && root.join("site/package.json").is_file();
    let total = if run_site { 10 } else { 9 };

    println!("==> [1/{total}] cargo fmt --all --check");
    run_status("cargo", &["fmt", "--all", "--check"], root)?;
    check_exercises_and_solutions_format(root)?;

    println!("==> [2/{total}] cargo clippy --workspace --all-targets --locked -- -D warnings");
    run_status(
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
        root,
    )?;

    println!("==> [3/{total}] cargo test --workspace --locked");
    run_status("cargo", &["test", "--workspace", "--locked"], root)?;

    println!("==> [4/{total}] check-compile-fail");
    compile_fail::check_all(root)?;

    println!("==> [5/{total}] check-exercises");
    exercises::check_all(root)?;

    println!("==> [6/{total}] check-quizzes");
    quizzes::check_all(root)?;

    println!("==> [7/{total}] check-run");
    run::check_all(root)?;

    println!("==> [8/{total}] check-book");
    book::check_all(root)?;

    println!("==> [9/{total}] cargo deny --locked check");
    run_status("cargo", &["deny", "--locked", "check"], root)?;

    if run_site {
        println!("==> [10/10] site-verify");
        run_site_verify(root)?;
    }

    println!("verify: ALL CHECKS PASSED");
    Ok(())
}

const RUSTFMT_MAX_BATCH_BYTES: usize = 8_192;

fn check_exercises_and_solutions_format(root: &Path) -> Result<(), String> {
    // Check exercises/ and solutions/ in bounded `rustfmt` batches rather than
    // `cargo fmt --manifest-path exercises/Cargo.toml --all --check`: once the
    // exercises workspace grew past ~160 packages (~320 `.rs` files), passing
    // every absolute file path in a single invocation exceeded Windows's
    // 32,767-character CreateProcess command-line limit (os error 206).
    let mut files = Vec::new();
    let ex_dir = root.join("exercises");
    if ex_dir.is_dir() {
        collect_rs_files(&ex_dir, &mut files)?;
    }
    let sol_dir = root.join("solutions");
    if sol_dir.is_dir() {
        collect_rs_files(&sol_dir, &mut files)?;
    }
    check_rustfmt_batches(root, &files)
}

fn check_rustfmt_batches(root: &Path, files: &[PathBuf]) -> Result<(), String> {
    let rel_paths: Vec<String> = files
        .iter()
        .map(|path| {
            path.strip_prefix(root)
                .unwrap_or(path)
                .to_string_lossy()
                .into_owned()
        })
        .collect();

    for batch in split_into_cmd_batches(&rel_paths, RUSTFMT_MAX_BATCH_BYTES) {
        let mut args = vec![
            "--config-path",
            "rustfmt.toml",
            "--edition",
            "2024",
            "--check",
        ];
        args.extend(batch.iter().map(String::as_str));
        run_status("rustfmt", &args, root)?;
    }
    Ok(())
}

fn split_into_cmd_batches(items: &[String], max_bytes: usize) -> Vec<Vec<String>> {
    let mut batches = Vec::new();
    let mut current = Vec::new();
    let mut current_bytes = 0usize;

    for item in items {
        let item_bytes = item.len() + 1;
        if !current.is_empty() && current_bytes + item_bytes > max_bytes {
            batches.push(std::mem::take(&mut current));
            current_bytes = 0;
        }
        current_bytes += item_bytes;
        current.push(item.clone());
    }
    if !current.is_empty() {
        batches.push(current);
    }
    batches
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("failed to read {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("target") {
                continue;
            }
            collect_rs_files(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    Ok(())
}

/// Runs `cargo +<toolchain> miri test -p <pkg>` for every lesson that uses `unsafe`
/// (detected by `unsafe_code = "allow"` or `"warn"` in its `Cargo.toml`).
fn run_miri(root: &Path, args: &[String]) -> Result<(), String> {
    let toolchain = args
        .first()
        .map(String::as_str)
        .unwrap_or("nightly-2026-12-06");
    let (_, lessons) = run::load_workspace_lessons(root)?;
    let mut checked = 0usize;

    for lesson in &lessons {
        let manifest = fs::read_to_string(&lesson.manifest_path)
            .map_err(|e| format!("failed to read '{}': {e}", lesson.manifest_path.display()))?;
        if manifest.contains("unsafe_code") {
            let plus = format!("+{toolchain}");
            run_status(
                "cargo",
                &[&plus, "miri", "test", "--locked", "-p", &lesson.name],
                root,
            )?;
            checked += 1;

            // Lesson 62 ships an opt-in `ub-demo` feature whose broken aliasing
            // variant MUST be caught by Miri as Undefined Behavior (BUILD.md, P4.2).
            if manifest.contains("ub-demo = []") {
                let output = crate::process::run_capture(
                    "cargo",
                    &[
                        &plus,
                        "miri",
                        "test",
                        "--locked",
                        "-p",
                        &lesson.name,
                        "--features",
                        "ub-demo",
                        "miri_catches_aliasing_ub_demo",
                    ],
                    root,
                )?;
                let combined = format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                if output.status.success() {
                    return Err(format!(
                        "{} --features ub-demo unexpectedly passed under Miri (expected Undefined Behavior)",
                        lesson.name
                    ));
                }
                if !combined.contains("Undefined Behavior") {
                    return Err(format!(
                        "{} --features ub-demo failed under Miri without reporting 'Undefined Behavior':\n{combined}",
                        lesson.name
                    ));
                }
                println!(
                    "check-miri: confirmed {} --features ub-demo is caught as Undefined Behavior",
                    lesson.name
                );
            }
        }
    }

    println!("check-miri: OK ({checked} unsafe lesson(s) checked with {toolchain})");
    Ok(())
}

/// Runs a registered `cargo-fuzz` target for a fixed number of inputs against
/// a temporary copy of its committed seed corpus so the checkout stays clean.
fn run_fuzz(root: &Path, args: &[String]) -> Result<(), String> {
    const TARGETS: &[(&str, &str)] = &[
        ("parse_ini", "lessons/63-fuzzing-and-property-tests/fuzz"),
        ("kv_log", "lessons/64-capstone-key-value-store/fuzz"),
    ];

    let Some(target) = args.first().map(String::as_str) else {
        let names: Vec<&str> = TARGETS.iter().map(|(name, _)| *name).collect();
        return Err(format!(
            "missing fuzz target name (available: {})",
            names.join(", ")
        ));
    };

    let Some((_, rel_fuzz_dir)) = TARGETS.iter().find(|(name, _)| *name == target) else {
        let names: Vec<&str> = TARGETS.iter().map(|(name, _)| *name).collect();
        return Err(format!(
            "unknown fuzz target '{target}' (available: {})",
            names.join(", ")
        ));
    };

    let runs: u64 = match args.get(1) {
        Some(raw) => raw
            .parse::<u64>()
            .map_err(|e| format!("invalid run count '{raw}': {e}"))?,
        None => 20_000,
    };
    let toolchain = args
        .get(2)
        .map(String::as_str)
        .unwrap_or("nightly-2026-12-06");

    let fuzz_dir = root.join(rel_fuzz_dir);
    let seeds_dir = fuzz_dir.join("seeds").join(target);
    let temp_corpus = crate::process::TempDir::new(&format!("fuzz-{target}"))?;
    if seeds_dir.is_dir() {
        crate::process::copy_dir_recursive(&seeds_dir, temp_corpus.path())?;
    }

    let plus = format!("+{toolchain}");
    let host_target = rustc_host_target(&plus, root)?;
    let fuzz_dir_str = fuzz_dir.to_string_lossy().into_owned();
    let corpus_str = temp_corpus.path().to_string_lossy().into_owned();
    let runs_arg = format!("-runs={runs}");

    run_status(
        "cargo",
        &[
            &plus,
            "fuzz",
            "run",
            "--target",
            &host_target,
            "--fuzz-dir",
            &fuzz_dir_str,
            target,
            &corpus_str,
            "--",
            &runs_arg,
        ],
        root,
    )?;

    println!("fuzz: OK ({target}, {runs} runs with {toolchain} on {host_target})");
    Ok(())
}

fn rustc_host_target(plus_toolchain: &str, root: &Path) -> Result<String, String> {
    let output = crate::process::run_capture("rustc", &[plus_toolchain, "-vV"], root)?;
    if !output.status.success() {
        return Err(format!(
            "failed to query rustc {plus_toolchain} host target:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    parse_rustc_host_target(&String::from_utf8_lossy(&output.stdout))
}

fn parse_rustc_host_target(version_output: &str) -> Result<String, String> {
    version_output
        .lines()
        .find_map(|line| {
            line.strip_prefix("host:")
                .map(|rest| rest.trim().to_string())
        })
        .filter(|host| !host.is_empty())
        .ok_or_else(|| format!("rustc -vV output missing 'host:' line:\n{version_output}"))
}

fn run_site_verify(root: &Path) -> Result<(), String> {
    let site_dir = root.join("site");
    if !site_dir.join("package.json").is_file() {
        return Err("site/ does not exist yet (Phase W)".to_string());
    }
    let pnpm = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };
    run_status(pnpm, &["install", "--frozen-lockfile"], &site_dir)?;
    run_status(pnpm, &["run", "check"], &site_dir)?;
    run_status(pnpm, &["run", "lint"], &site_dir)?;
    run_status(pnpm, &["test"], &site_dir)?;
    run_status(pnpm, &["run", "build"], &site_dir)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::{RunSpec, TempDir, run_capped};
    use std::time::Duration;

    #[test]
    fn lesson_18_has_no_redundant_clones() {
        let root = workspace_root().expect("workspace root");
        let tmp = TempDir::new("l18-clippy").expect("temp dir");
        let target_str = tmp.path().to_string_lossy().into_owned();
        let args: Vec<String> = [
            "clippy",
            "-p",
            "l18-text-statistics",
            "--all-targets",
            "--locked",
            "--target-dir",
            &target_str,
            "--",
            "-D",
            "warnings",
            "-D",
            "clippy::redundant_clone",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        let output = run_capped(&RunSpec {
            program: Path::new("cargo"),
            args: &args,
            cwd: Some(&root),
            stdin: &[],
            timeout: Duration::from_secs(120),
            max_output_bytes: 1024 * 1024,
        })
        .expect("cargo clippy invocation should run");

        assert!(
            output.exit_code == Some(0),
            "l18-text-statistics failed clippy::redundant_clone:\n{}\n{}",
            output.stdout,
            output.stderr
        );

        let source = fs::read_to_string(root.join("lessons/18-text-statistics/src/main.rs"))
            .expect("lesson 18 source should exist");
        let code_lines_with_clone: Vec<&str> = source
            .lines()
            .filter(|line| {
                let trimmed = line.trim();
                !trimmed.starts_with("//") && trimmed.contains(".clone()")
            })
            .collect();
        assert!(
            code_lines_with_clone.is_empty(),
            "Lesson 18 should not contain `.clone()` calls in code: {code_lines_with_clone:?}"
        );
    }

    #[test]
    fn rustfmt_batches_stay_under_windows_command_limit_and_skip_target() {
        let fake_paths: Vec<String> = (0..400)
            .map(|i| {
                format!(
                    "exercises/58-memory-layout-and-performance/{i}-compact-layout/tests/check.rs"
                )
            })
            .collect();
        let batches = split_into_cmd_batches(&fake_paths, RUSTFMT_MAX_BATCH_BYTES);
        assert!(
            batches.len() >= 3,
            "expected multiple batches for 400 exercise paths, got {}",
            batches.len()
        );
        let flattened: Vec<String> = batches.iter().flatten().cloned().collect();
        assert_eq!(flattened, fake_paths);
        for batch in &batches {
            let total_bytes: usize = batch.iter().map(|p| p.len() + 1).sum();
            assert!(
                total_bytes <= RUSTFMT_MAX_BATCH_BYTES,
                "batch exceeded limit: {total_bytes} > {RUSTFMT_MAX_BATCH_BYTES}"
            );
        }

        let tmp = TempDir::new("collect-rs").expect("temp dir");
        fs::create_dir_all(tmp.path().join("01-hello/src")).expect("create src");
        fs::create_dir_all(tmp.path().join("target/debug")).expect("create target");
        fs::write(tmp.path().join("01-hello/src/lib.rs"), "pub fn ok() {}\n").expect("write lib");
        fs::write(
            tmp.path().join("target/debug/generated.rs"),
            "fn bad() {}\n",
        )
        .expect("write target file");

        let mut collected = Vec::new();
        collect_rs_files(tmp.path(), &mut collected).expect("collect rs files");
        assert_eq!(collected.len(), 1);
        assert!(collected[0].ends_with("01-hello/src/lib.rs"));
    }

    #[test]
    fn parse_rustc_host_target_extracts_triple() {
        let sample = "\
rustc 1.99.0-nightly (012345678 2026-12-06)
binary: rustc
host: x86_64-unknown-linux-gnu
release: 1.99.0-nightly
";
        assert_eq!(
            parse_rustc_host_target(sample).expect("host triple"),
            "x86_64-unknown-linux-gnu"
        );
        assert!(parse_rustc_host_target("rustc 1.99.0\n").is_err());
    }
}
