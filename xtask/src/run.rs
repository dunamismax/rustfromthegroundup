//! Lesson run-case checker (`check-run`) and dependency allowlist enforcement
//! (`D-10`, `Q-3`).

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::json::{self, JsonValue};
use crate::process::{RunSpec, run_capped, run_capture, run_status};

const DEFAULT_TIMEOUT_SECS: u64 = 10;
const DEFAULT_MAX_OUTPUT_BYTES: usize = 65_536;

/// Crates approved for Parts 5-8 lessons (`BUILD.md`, `Q-3`).
const Q3_ALLOWLIST: &[&str] = &[
    "anyhow",
    "thiserror",
    "clap",
    "serde",
    "serde_json",
    "tokio",
    "cc",
    "proptest",
];

#[derive(Debug, Clone)]
pub struct LessonPackage {
    pub slug: String,
    pub number: u32,
    pub name: String,
    pub manifest_path: PathBuf,
    pub bin_names: Vec<String>,
    pub external_deps: Vec<String>,
    pub metadata: Option<JsonValue>,
}

#[derive(Debug, Clone)]
pub struct RunCase {
    pub name: String,
    pub kind: Option<String>,
    pub args: Vec<String>,
    pub stdin: String,
    pub exit_code: i32,
    pub stdout_contains: Vec<String>,
    pub stdout_equals: Option<String>,
    pub stderr_contains: Vec<String>,
    pub timeout: Duration,
    pub max_output_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct CourseMetadata {
    pub platform: Option<String>,
    pub reads_input: bool,
    pub run_cases: Vec<RunCase>,
}

pub fn load_workspace_lessons(root: &Path) -> Result<(PathBuf, Vec<LessonPackage>), String> {
    let output = run_capture(
        "cargo",
        &["metadata", "--format-version", "1", "--no-deps", "--locked"],
        root,
    )?;
    if !output.status.success() {
        return Err(format!(
            "`cargo metadata` failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("non-UTF-8 `cargo metadata` output: {e}"))?;
    let meta = json::parse(&stdout)?;

    let target_dir = meta
        .get("target_directory")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| "missing `target_directory` in `cargo metadata`".to_string())?;
    let packages = meta
        .get("packages")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| "missing `packages` in `cargo metadata`".to_string())?;

    let lessons_root = root
        .join("lessons")
        .canonicalize()
        .unwrap_or_else(|_| root.join("lessons"));

    let mut lessons = Vec::new();
    for pkg in packages {
        let manifest_str = pkg
            .get("manifest_path")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| "package missing `manifest_path`".to_string())?;
        let manifest_path = PathBuf::from(manifest_str);
        let canon_manifest = manifest_path
            .canonicalize()
            .unwrap_or_else(|_| manifest_path.clone());
        let Ok(rel) = canon_manifest.strip_prefix(&lessons_root) else {
            continue;
        };
        let mut comps = rel.components();
        let Some(first) = comps.next() else {
            continue;
        };
        let slug = first.as_os_str().to_string_lossy().into_owned();
        let number = parse_lesson_number(&slug)?;

        let name = pkg
            .get("name")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("package at '{}' missing name", manifest_path.display()))?
            .to_string();

        let mut bin_names = Vec::new();
        if let Some(targets) = pkg.get("targets").and_then(JsonValue::as_array) {
            for target in targets {
                let is_bin = target
                    .get("kind")
                    .and_then(JsonValue::as_array)
                    .is_some_and(|kinds| kinds.iter().any(|k| k.as_str() == Some("bin")));
                if is_bin && let Some(tname) = target.get("name").and_then(JsonValue::as_str) {
                    bin_names.push(tname.to_string());
                }
            }
        }

        let mut external_deps = Vec::new();
        if let Some(deps) = pkg.get("dependencies").and_then(JsonValue::as_array) {
            for dep in deps {
                // Path dependencies are local workspace helpers; external registry deps have null `path`.
                let is_path = dep.get("path").is_some_and(|p| p.as_str().is_some());
                if !is_path && let Some(dname) = dep.get("name").and_then(JsonValue::as_str) {
                    external_deps.push(dname.to_string());
                }
            }
        }

        let metadata = pkg.get("metadata").cloned();
        lessons.push(LessonPackage {
            slug,
            number,
            name,
            manifest_path,
            bin_names,
            external_deps,
            metadata,
        });
    }

    lessons.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok((PathBuf::from(target_dir), lessons))
}

pub fn parse_lesson_number(slug: &str) -> Result<u32, String> {
    let bytes = slug.as_bytes();
    if bytes.len() < 4
        || !bytes[0].is_ascii_digit()
        || !bytes[1].is_ascii_digit()
        || bytes[2] != b'-'
    {
        return Err(format!(
            "lesson directory '{slug}' must use zero-padded NN-slug format (e.g. 01-hello-world)"
        ));
    }
    if !slug[3..]
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(format!(
            "lesson slug '{slug}' may only contain lowercase ASCII letters, digits, and hyphens"
        ));
    }
    slug[..2]
        .parse::<u32>()
        .map_err(|e| format!("invalid lesson number in '{slug}': {e}"))
}

fn check_lesson_dependencies(lesson: &LessonPackage) -> Result<(), String> {
    if lesson.number <= 38 && !lesson.external_deps.is_empty() {
        return Err(format!(
            "lesson '{}' (Parts 1-4) must use only the standard library (D-10), found dependencies: {:?}",
            lesson.slug, lesson.external_deps
        ));
    }
    for dep in &lesson.external_deps {
        if !Q3_ALLOWLIST.contains(&dep.as_str()) {
            return Err(format!(
                "lesson '{}' depends on '{dep}', which is not on the Q-3 allowlist ({Q3_ALLOWLIST:?})",
                lesson.slug
            ));
        }
    }
    Ok(())
}

fn parse_course_metadata(lesson: &LessonPackage) -> Result<CourseMetadata, String> {
    let course = lesson
        .metadata
        .as_ref()
        .and_then(|m| m.get("course"))
        .ok_or_else(|| {
            format!(
                "lesson '{}' ({}) is missing [package.metadata.course]",
                lesson.slug,
                lesson.manifest_path.display()
            )
        })?;

    let platform = course
        .get("platform")
        .and_then(JsonValue::as_str)
        .map(ToString::to_string);
    let reads_input = course
        .get("reads_input")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false);

    let raw_cases = course
        .get("run")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| {
            format!(
                "lesson '{}' is missing [[package.metadata.course.run]] cases",
                lesson.slug
            )
        })?;

    if raw_cases.is_empty() {
        return Err(format!(
            "lesson '{}' must define at least one [[package.metadata.course.run]] case",
            lesson.slug
        ));
    }

    let mut run_cases = Vec::with_capacity(raw_cases.len());
    for (idx, raw) in raw_cases.iter().enumerate() {
        let name = raw
            .get("name")
            .and_then(JsonValue::as_str)
            .map_or_else(|| format!("case-{}", idx + 1), ToString::to_string);
        let kind = raw
            .get("kind")
            .and_then(JsonValue::as_str)
            .map(ToString::to_string);
        let args = extract_string_array(raw.get("args"))?;
        let stdin = raw
            .get("stdin")
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .to_string();
        #[allow(clippy::cast_possible_truncation)]
        let exit_code = raw
            .get("exit_code")
            .and_then(JsonValue::as_i64)
            .unwrap_or(0) as i32;
        let stdout_contains = extract_string_array(raw.get("stdout_contains"))?;
        let stdout_equals = raw
            .get("stdout_equals")
            .and_then(JsonValue::as_str)
            .map(ToString::to_string);
        let stderr_contains = extract_string_array(raw.get("stderr_contains"))?;
        let timeout_secs = raw
            .get("timeout_secs")
            .and_then(JsonValue::as_u64)
            .unwrap_or(DEFAULT_TIMEOUT_SECS);
        let max_output_bytes = raw
            .get("max_output_bytes")
            .and_then(JsonValue::as_u64)
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(DEFAULT_MAX_OUTPUT_BYTES);

        run_cases.push(RunCase {
            name,
            kind,
            args,
            stdin,
            exit_code,
            stdout_contains,
            stdout_equals,
            stderr_contains,
            timeout: Duration::from_secs(timeout_secs),
            max_output_bytes,
        });
    }

    validate_reads_input_coverage(&lesson.slug, reads_input, &run_cases)?;

    Ok(CourseMetadata {
        platform,
        reads_input,
        run_cases,
    })
}

fn validate_reads_input_coverage(
    slug: &str,
    reads_input: bool,
    cases: &[RunCase],
) -> Result<(), String> {
    if !reads_input {
        return Ok(());
    }
    let has_valid = cases.iter().any(|c| c.kind.as_deref() == Some("valid"));
    let has_garbage = cases.iter().any(|c| c.kind.as_deref() == Some("garbage"));
    let has_eof = cases.iter().any(|c| c.kind.as_deref() == Some("eof"));
    let mut missing = Vec::new();
    if !has_valid {
        missing.push("valid");
    }
    if !has_garbage {
        missing.push("garbage");
    }
    if !has_eof {
        missing.push("eof");
    }
    if !missing.is_empty() {
        return Err(format!(
            "lesson '{slug}' sets reads_input = true but is missing run cases with kind: {missing:?}"
        ));
    }
    Ok(())
}

fn extract_string_array(val: Option<&JsonValue>) -> Result<Vec<String>, String> {
    let Some(v) = val else {
        return Ok(Vec::new());
    };
    let arr = v
        .as_array()
        .ok_or_else(|| "expected array of strings in course metadata".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let s = item
            .as_str()
            .ok_or_else(|| "expected string element in course metadata array".to_string())?;
        out.push(s.to_string());
    }
    Ok(out)
}

fn platform_matches(platform: Option<&str>) -> bool {
    match platform {
        None | Some("all") => true,
        Some("unix") => cfg!(unix),
        Some("windows") => cfg!(windows),
        Some(_) => false,
    }
}

pub fn evaluate_run_case(binary: &Path, case: &RunCase, label: &str) -> Result<(), String> {
    let outcome = run_capped(&RunSpec {
        program: binary,
        args: &case.args,
        cwd: None,
        stdin: case.stdin.as_bytes(),
        timeout: case.timeout,
        max_output_bytes: case.max_output_bytes,
    })?;

    if outcome.timed_out {
        return Err(format!(
            "{label} [{}]: timed out after {:?}",
            case.name, case.timeout
        ));
    }
    if outcome.output_exceeded {
        return Err(format!(
            "{label} [{}]: output exceeded cap of {} bytes",
            case.name, case.max_output_bytes
        ));
    }
    if outcome.exit_code != Some(case.exit_code) {
        return Err(format!(
            "{label} [{}]: expected exit code {}, got {:?}\nstdout:\n{}\nstderr:\n{}",
            case.name, case.exit_code, outcome.exit_code, outcome.stdout, outcome.stderr
        ));
    }
    if let Some(expected) = &case.stdout_equals
        && outcome.stdout != *expected
    {
        return Err(format!(
            "{label} [{}]: stdout mismatch\nexpected:\n{expected:?}\ngot:\n{:?}",
            case.name, outcome.stdout
        ));
    }
    for fragment in &case.stdout_contains {
        if !outcome.stdout.contains(fragment) {
            return Err(format!(
                "{label} [{}]: stdout missing expected fragment {fragment:?}\nactual stdout:\n{}",
                case.name, outcome.stdout
            ));
        }
    }
    for fragment in &case.stderr_contains {
        if !outcome.stderr.contains(fragment) {
            return Err(format!(
                "{label} [{}]: stderr missing expected fragment {fragment:?}\nactual stderr:\n{}",
                case.name, outcome.stderr
            ));
        }
    }
    Ok(())
}

pub fn check_all(root: &Path) -> Result<(), String> {
    let (target_dir, lessons) = load_workspace_lessons(root)?;
    if lessons.is_empty() {
        println!("check-run: OK (0 lessons in workspace)");
        return Ok(());
    }

    for lesson in &lessons {
        let expected_pkg = format!("l{}", lesson.slug);
        if lesson.name != expected_pkg {
            return Err(format!(
                "lesson directory '{}' has package name '{}', expected '{expected_pkg}'",
                lesson.slug, lesson.name
            ));
        }
        check_lesson_dependencies(lesson)?;
    }

    // Build all lesson binaries in one pass for speed.
    run_status(
        "cargo",
        &["build", "--workspace", "--bins", "--locked"],
        root,
    )?;

    let debug_dir = target_dir.join("debug");
    let mut total_cases = 0usize;

    for lesson in &lessons {
        let course = parse_course_metadata(lesson)?;
        if !platform_matches(course.platform.as_deref()) {
            println!(
                "check-run: skipping {} (platform = {:?})",
                lesson.name, course.platform
            );
            continue;
        }
        let bin_name = lesson
            .bin_names
            .first()
            .ok_or_else(|| format!("lesson '{}' has no binary target", lesson.name))?;
        let binary = debug_dir.join(format!("{bin_name}{}", std::env::consts::EXE_SUFFIX));
        if !binary.is_file() {
            return Err(format!(
                "expected built binary '{}' for lesson '{}'",
                binary.display(),
                lesson.name
            ));
        }
        let _ = course.reads_input;
        for case in &course.run_cases {
            evaluate_run_case(&binary, case, &lesson.name)?;
            total_cases += 1;
        }
    }

    println!(
        "check-run: OK ({} lesson(s), {total_cases} run case(s) verified)",
        lessons.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::TempDir;
    use std::fs;

    fn compile_temp_bin(dir: &Path, name: &str, src: &str) -> PathBuf {
        let rs = dir.join(format!("{name}.rs"));
        let bin = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        fs::write(&rs, src).expect("write test binary source");
        let bin_str = bin.to_string_lossy().into_owned();
        let rs_str = rs.to_string_lossy().into_owned();
        let out = run_capture(
            "rustc",
            &["--edition", "2024", "-o", &bin_str, &rs_str],
            dir,
        )
        .expect("run rustc");
        assert!(
            out.status.success(),
            "failed to compile test binary: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        bin
    }

    #[test]
    fn passes_matching_output_and_rejects_mismatch() {
        let tmp = TempDir::new("run-ok").expect("temp dir");
        let bin = compile_temp_bin(
            tmp.path(),
            "hello",
            "fn main() { println!(\"Hello, World!\"); }\n",
        );

        let good = RunCase {
            name: "good".to_string(),
            kind: None,
            args: Vec::new(),
            stdin: String::new(),
            exit_code: 0,
            stdout_contains: vec!["Hello, World!".to_string()],
            stdout_equals: Some("Hello, World!\n".to_string()),
            stderr_contains: Vec::new(),
            timeout: Duration::from_secs(5),
            max_output_bytes: 1024,
        };
        evaluate_run_case(&bin, &good, "test").expect("matching case passes");

        let bad_stdout = RunCase {
            stdout_equals: Some("Goodbye!\n".to_string()),
            ..good.clone()
        };
        assert!(evaluate_run_case(&bin, &bad_stdout, "test").is_err());

        let bad_exit = RunCase {
            exit_code: 1,
            ..good
        };
        assert!(evaluate_run_case(&bin, &bad_exit, "test").is_err());
    }

    #[test]
    fn enforces_timeout_and_output_cap() {
        let tmp = TempDir::new("run-limits").expect("temp dir");
        let sleeper = compile_temp_bin(
            tmp.path(),
            "sleeper",
            "fn main() { std::thread::sleep(std::time::Duration::from_secs(30)); }\n",
        );
        let timeout_case = RunCase {
            name: "hang".to_string(),
            kind: None,
            args: Vec::new(),
            stdin: String::new(),
            exit_code: 0,
            stdout_contains: Vec::new(),
            stdout_equals: None,
            stderr_contains: Vec::new(),
            timeout: Duration::from_millis(250),
            max_output_bytes: 1024,
        };
        let err = evaluate_run_case(&sleeper, &timeout_case, "test")
            .expect_err("hanging process must time out");
        assert!(err.contains("timed out"), "unexpected error: {err}");

        let flooder = compile_temp_bin(
            tmp.path(),
            "flooder",
            "fn main() { for _ in 0..10_000 { println!(\"0123456789abcdef\"); } }\n",
        );
        let cap_case = RunCase {
            name: "flood".to_string(),
            timeout: Duration::from_secs(5),
            max_output_bytes: 512,
            ..timeout_case
        };
        let err = evaluate_run_case(&flooder, &cap_case, "test")
            .expect_err("runaway output must exceed cap");
        assert!(err.contains("exceeded cap"), "unexpected error: {err}");
    }

    #[test]
    fn requires_valid_garbage_eof_when_reads_input() {
        let only_valid = vec![RunCase {
            name: "ok".to_string(),
            kind: Some("valid".to_string()),
            args: Vec::new(),
            stdin: "42\n".to_string(),
            exit_code: 0,
            stdout_contains: Vec::new(),
            stdout_equals: None,
            stderr_contains: Vec::new(),
            timeout: Duration::from_secs(5),
            max_output_bytes: 1024,
        }];
        let err = validate_reads_input_coverage("06-reading-input", true, &only_valid)
            .expect_err("missing garbage and eof must fail");
        assert!(err.contains("garbage") && err.contains("eof"));
    }
}
