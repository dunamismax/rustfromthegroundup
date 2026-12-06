//! Quiz checker (`check-quizzes`) and Markdown renderer for `quizzes/NN-slug.toml`.
//!
//! Compiles and executes every quiz snippet with the pinned `rustc` toolchain
//! so answer keys are always produced and verified by the compiler itself.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::compile_fail::check_rustc_error_code;
use crate::process::{RunSpec, TempDir, normalize_newlines, run_capped, run_capture};
use crate::toml_mini::{self, TomlValue};

const QUIZ_TIMEOUT: Duration = Duration::from_secs(10);
const QUIZ_MAX_OUTPUT_BYTES: usize = 65_536;

#[derive(Debug, Clone)]
pub enum QuestionKind {
    Output {
        answer: String,
    },
    Compile {
        compiles: bool,
        error_code: Option<String>,
        answer: Option<String>,
    },
    Panic {
        panics: bool,
        panic_contains: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct QuizQuestion {
    pub id: String,
    pub prompt: String,
    pub snippet: String,
    pub kind: QuestionKind,
    pub options: Vec<String>,
    pub correct_option: usize,
    pub explanation: String,
}

#[derive(Debug, Clone)]
pub struct Quiz {
    pub lesson: String,
    pub questions: Vec<QuizQuestion>,
}

pub fn load_quiz(root: &Path, slug: &str) -> Result<Quiz, String> {
    let path = root.join("quizzes").join(format!("{slug}.toml"));
    parse_quiz_file(&path, Some(slug))
}

pub fn parse_quiz_file(path: &Path, expected_slug: Option<&str>) -> Result<Quiz, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("failed to read quiz file '{}': {e}", path.display()))?;
    let doc = toml_mini::parse(&raw)
        .map_err(|e| format!("failed to parse quiz '{}': {e}", path.display()))?;

    let lesson = doc
        .get("lesson")
        .and_then(TomlValue::as_str)
        .ok_or_else(|| format!("quiz '{}' missing `lesson` field", path.display()))?
        .to_string();

    if let Some(expected) = expected_slug
        && lesson != expected
    {
        return Err(format!(
            "quiz '{}' declares lesson = '{lesson}', expected '{expected}'",
            path.display()
        ));
    }

    let raw_questions = doc
        .get("question")
        .and_then(TomlValue::as_array)
        .ok_or_else(|| format!("quiz '{}' missing `[[question]]` entries", path.display()))?;

    let mut seen_ids = BTreeSet::new();
    let mut questions = Vec::with_capacity(raw_questions.len());

    for (idx, q) in raw_questions.iter().enumerate() {
        let label = format!("{} question #{}", path.display(), idx + 1);
        let id = q
            .get("id")
            .and_then(TomlValue::as_str)
            .ok_or_else(|| format!("{label}: missing `id`"))?
            .to_string();
        if !seen_ids.insert(id.clone()) {
            return Err(format!("{label}: duplicate question id '{id}'"));
        }

        let prompt = q
            .get("prompt")
            .and_then(TomlValue::as_str)
            .ok_or_else(|| format!("{label} ({id}): missing `prompt`"))?
            .trim()
            .to_string();
        let snippet = q
            .get("snippet")
            .and_then(TomlValue::as_str)
            .ok_or_else(|| format!("{label} ({id}): missing `snippet`"))?
            .to_string();
        let kind_str = q
            .get("kind")
            .and_then(TomlValue::as_str)
            .ok_or_else(|| format!("{label} ({id}): missing `kind`"))?;

        let kind = match kind_str {
            "output" => {
                let answer = q
                    .get("answer")
                    .and_then(TomlValue::as_str)
                    .ok_or_else(|| format!("{label} ({id}): kind='output' requires `answer`"))?;
                QuestionKind::Output {
                    answer: normalize_newlines(answer),
                }
            }
            "compile" => {
                let compiles = q
                    .get("compiles")
                    .and_then(TomlValue::as_bool)
                    .ok_or_else(|| format!("{label} ({id}): kind='compile' requires `compiles`"))?;
                let error_code = q
                    .get("error_code")
                    .and_then(TomlValue::as_str)
                    .map(ToString::to_string);
                if !compiles && error_code.is_none() {
                    return Err(format!(
                        "{label} ({id}): compiles = false requires `error_code`"
                    ));
                }
                if compiles && error_code.is_some() {
                    return Err(format!(
                        "{label} ({id}): compiles = true must not specify `error_code`"
                    ));
                }
                let answer = q
                    .get("answer")
                    .and_then(TomlValue::as_str)
                    .map(normalize_newlines);
                QuestionKind::Compile {
                    compiles,
                    error_code,
                    answer,
                }
            }
            "panic" => {
                let panics = q
                    .get("panics")
                    .and_then(TomlValue::as_bool)
                    .ok_or_else(|| format!("{label} ({id}): kind='panic' requires `panics`"))?;
                let panic_contains = q
                    .get("panic_contains")
                    .and_then(TomlValue::as_str)
                    .map(ToString::to_string);
                QuestionKind::Panic {
                    panics,
                    panic_contains,
                }
            }
            other => {
                return Err(format!(
                    "{label} ({id}): unknown kind '{other}' (expected 'output', 'compile', or 'panic')"
                ));
            }
        };

        let raw_options = q
            .get("options")
            .and_then(TomlValue::as_array)
            .ok_or_else(|| format!("{label} ({id}): missing `options` array"))?;
        let mut options = Vec::with_capacity(raw_options.len());
        let mut unique_opts = BTreeSet::new();
        for opt in raw_options {
            let s = opt
                .as_str()
                .ok_or_else(|| format!("{label} ({id}): option must be a string"))?
                .to_string();
            if !unique_opts.insert(s.clone()) {
                return Err(format!("{label} ({id}): duplicate option {s:?}"));
            }
            options.push(s);
        }
        if options.len() < 2 {
            return Err(format!("{label} ({id}): must have at least 2 options"));
        }

        let correct_raw = q
            .get("correct_option")
            .and_then(TomlValue::as_i64)
            .ok_or_else(|| format!("{label} ({id}): missing `correct_option`"))?;
        let correct_option = usize::try_from(correct_raw)
            .map_err(|_| format!("{label} ({id}): invalid `correct_option` {correct_raw}"))?;
        if correct_option >= options.len() {
            return Err(format!(
                "{label} ({id}): `correct_option` ({correct_option}) out of bounds for {} options",
                options.len()
            ));
        }

        let explanation = q
            .get("explanation")
            .and_then(TomlValue::as_str)
            .ok_or_else(|| format!("{label} ({id}): missing `explanation`"))?
            .trim()
            .to_string();
        if explanation.is_empty() {
            return Err(format!("{label} ({id}): `explanation` cannot be empty"));
        }

        questions.push(QuizQuestion {
            id,
            prompt,
            snippet,
            kind,
            options,
            correct_option,
            explanation,
        });
    }

    Ok(Quiz { lesson, questions })
}

pub fn verify_question(snippet_dir: &Path, q: &QuizQuestion, label: &str) -> Result<(), String> {
    let snippet_path = snippet_dir.join(&q.snippet);
    if !snippet_path.is_file() {
        return Err(format!(
            "{label} ({}): missing snippet '{}'",
            q.id,
            snippet_path.display()
        ));
    }

    match &q.kind {
        QuestionKind::Output { answer } => {
            let tmp = TempDir::new("quiz-out")?;
            let bin = compile_snippet(&snippet_path, tmp.path(), label, &q.id)?;
            let outcome = run_snippet(&bin, label, &q.id)?;
            if outcome.exit_code != Some(0) {
                return Err(format!(
                    "{label} ({}): snippet exited with {:?}, expected 0\nstderr:\n{}",
                    q.id, outcome.exit_code, outcome.stderr
                ));
            }
            if outcome.stdout != *answer {
                return Err(format!(
                    "{label} ({}): stdout mismatch\nexpected: {answer:?}\nactual:   {:?}",
                    q.id, outcome.stdout
                ));
            }
            let expected_opt = answer.trim_end_matches('\n');
            let chosen_opt = &q.options[q.correct_option];
            if chosen_opt != expected_opt {
                return Err(format!(
                    "{label} ({}): correct_option ({:?}) does not match verified output ({expected_opt:?})",
                    q.id, chosen_opt
                ));
            }
        }
        QuestionKind::Compile {
            compiles,
            error_code,
            answer,
        } => {
            if *compiles {
                let tmp = TempDir::new("quiz-comp-ok")?;
                let bin = compile_snippet(&snippet_path, tmp.path(), label, &q.id)?;
                if let Some(expected_out) = answer {
                    let outcome = run_snippet(&bin, label, &q.id)?;
                    if outcome.exit_code != Some(0) || outcome.stdout != *expected_out {
                        return Err(format!(
                            "{label} ({}): compiled snippet output mismatch\nexpected: {expected_out:?}\nactual:   {:?} (exit {:?})",
                            q.id, outcome.stdout, outcome.exit_code
                        ));
                    }
                }
            } else {
                let code = error_code
                    .as_deref()
                    .ok_or_else(|| format!("{label} ({}): missing error_code", q.id))?;
                check_rustc_error_code(&snippet_path, "bin", code)
                    .map_err(|e| format!("{label} ({}): {e}", q.id))?;
                let chosen_opt = &q.options[q.correct_option];
                if !chosen_opt.contains(code) {
                    return Err(format!(
                        "{label} ({}): correct_option ({chosen_opt:?}) must state error code {code}",
                        q.id
                    ));
                }
            }
        }
        QuestionKind::Panic {
            panics,
            panic_contains,
        } => {
            let tmp = TempDir::new("quiz-panic")?;
            let bin = compile_snippet(&snippet_path, tmp.path(), label, &q.id)?;
            let outcome = run_snippet(&bin, label, &q.id)?;
            let actually_panicked =
                outcome.exit_code != Some(0) && outcome.stderr.contains("panicked at");
            if *panics {
                if !actually_panicked {
                    return Err(format!(
                        "{label} ({}): expected snippet to panic, but exit={:?}, stderr={:?}",
                        q.id, outcome.exit_code, outcome.stderr
                    ));
                }
                if let Some(needle) = panic_contains
                    && !outcome.stderr.contains(needle)
                {
                    return Err(format!(
                        "{label} ({}): panic stderr did not contain {needle:?}\nactual stderr:\n{}",
                        q.id, outcome.stderr
                    ));
                }
            } else if actually_panicked || outcome.exit_code != Some(0) {
                return Err(format!(
                    "{label} ({}): expected snippet NOT to panic, but exit={:?}, stderr={:?}",
                    q.id, outcome.exit_code, outcome.stderr
                ));
            }
        }
    }

    Ok(())
}

fn compile_snippet(
    snippet_path: &Path,
    out_dir: &Path,
    label: &str,
    qid: &str,
) -> Result<PathBuf, String> {
    let bin = out_dir.join(format!("quiz_{qid}{}", std::env::consts::EXE_SUFFIX));
    let bin_str = bin.to_string_lossy().into_owned();
    let snippet_str = snippet_path.to_string_lossy().into_owned();
    let out = run_capture(
        "rustc",
        &[
            "--edition",
            "2024",
            "--crate-type",
            "bin",
            "-o",
            &bin_str,
            &snippet_str,
        ],
        out_dir,
    )?;
    if !out.status.success() {
        return Err(format!(
            "{label} ({qid}): snippet failed to compile:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(bin)
}

fn run_snippet(bin: &Path, label: &str, qid: &str) -> Result<crate::process::RunOutcome, String> {
    let outcome = run_capped(&RunSpec {
        program: bin,
        args: &[],
        cwd: None,
        stdin: &[],
        timeout: QUIZ_TIMEOUT,
        max_output_bytes: QUIZ_MAX_OUTPUT_BYTES,
    })?;
    if outcome.timed_out {
        return Err(format!("{label} ({qid}): quiz snippet timed out"));
    }
    if outcome.output_exceeded {
        return Err(format!("{label} ({qid}): quiz snippet exceeded output cap"));
    }
    Ok(outcome)
}

pub fn check_all(root: &Path) -> Result<(), String> {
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

    let quizzes_dir = root.join("quizzes");
    let mut quiz_slugs = BTreeSet::new();
    if quizzes_dir.is_dir() {
        for entry in fs::read_dir(&quizzes_dir)
            .map_err(|e| format!("failed to read {}: {e}", quizzes_dir.display()))?
            .filter_map(Result::ok)
        {
            let p = entry.path();
            if p.is_file()
                && p.extension().and_then(|e| e.to_str()) == Some("toml")
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
            {
                quiz_slugs.insert(stem.to_string());
            }
        }
    }

    for slug in &lesson_slugs {
        if !quiz_slugs.contains(slug) {
            return Err(format!(
                "lesson '{slug}' is missing its quiz file 'quizzes/{slug}.toml'"
            ));
        }
    }
    for slug in &quiz_slugs {
        if !lesson_slugs.contains(slug) {
            return Err(format!(
                "orphan quiz file 'quizzes/{slug}.toml' has no matching lesson in lessons/"
            ));
        }
    }

    let mut total_questions = 0usize;
    for slug in &lesson_slugs {
        let quiz_path = quizzes_dir.join(format!("{slug}.toml"));
        let quiz = parse_quiz_file(&quiz_path, Some(slug))?;
        if !(3..=6).contains(&quiz.questions.len()) {
            return Err(format!(
                "quiz '{}' must have 3 to 6 questions (AGENTS.md, section 12), found {}",
                quiz_path.display(),
                quiz.questions.len()
            ));
        }
        let snippet_dir = quizzes_dir.join(slug);
        for q in &quiz.questions {
            verify_question(&snippet_dir, q, slug)?;
            total_questions += 1;
        }
    }

    println!(
        "check-quizzes: OK ({} quiz(zes), {total_questions} question(s) verified)",
        lesson_slugs.len()
    );
    Ok(())
}

/// Renders a lesson's quiz as Markdown for the mdBook preprocessor.
pub fn render_quiz_markdown(root: &Path, slug: &str) -> Result<String, String> {
    let quiz = load_quiz(root, slug)?;
    let snippet_dir = root.join("quizzes").join(&quiz.lesson);
    let mut out = String::new();

    for (idx, q) in quiz.questions.iter().enumerate() {
        let snippet_path = snippet_dir.join(&q.snippet);
        let code = normalize_newlines(
            &fs::read_to_string(&snippet_path)
                .map_err(|e| format!("failed to read '{}': {e}", snippet_path.display()))?,
        );

        let _ = writeln!(out, "### Question {}: {}\n", idx + 1, q.prompt);
        out.push_str("```rust,noplayground\n");
        out.push_str(code.trim_end_matches('\n'));
        out.push_str("\n```\n\n");

        for (opt_idx, opt) in q.options.iter().enumerate() {
            let letter = (b'A' + u8::try_from(opt_idx).unwrap_or(0)) as char;
            if opt.contains('\n') {
                let _ = writeln!(out, "- **{letter}.**\n");
                out.push_str("  ```text\n");
                for line in opt.lines() {
                    let _ = writeln!(out, "  {line}");
                }
                out.push_str("  ```\n");
            } else {
                let _ = writeln!(out, "- **{letter}.** {opt}");
            }
        }

        let correct_letter = (b'A' + u8::try_from(q.correct_option).unwrap_or(0)) as char;
        let correct_text = &q.options[q.correct_option];
        out.push_str("\n<details>\n<summary>Show answer</summary>\n\n");
        if correct_text.contains('\n') {
            let _ = writeln!(out, "**Answer:** **{correct_letter}**\n");
            out.push_str("```text\n");
            out.push_str(correct_text);
            out.push_str("\n```\n\n");
        } else {
            let _ = writeln!(out, "**Answer:** **{correct_letter}** — {correct_text}\n");
        }
        let _ = writeln!(out, "{}\n", q.explanation);
        out.push_str("</details>\n\n");
    }

    Ok(out.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_output_compile_and_panic_questions_and_rejects_wrong_keys() {
        let tmp = TempDir::new("quiz-self-test").expect("temp dir");
        fs::write(
            tmp.path().join("q_out.rs"),
            "fn main() { println!(\"42\"); }\n",
        )
        .expect("write");
        fs::write(
            tmp.path().join("q_err.rs"),
            "fn main() { println(\"no bang\"); }\n",
        )
        .expect("write");
        fs::write(
            tmp.path().join("q_panic.rs"),
            "fn main() { panic!(\"boom\"); }\n",
        )
        .expect("write");

        let ok_out = QuizQuestion {
            id: "q1".to_string(),
            prompt: "What does this print?".to_string(),
            snippet: "q_out.rs".to_string(),
            kind: QuestionKind::Output {
                answer: "42\n".to_string(),
            },
            options: vec!["42".to_string(), "41".to_string()],
            correct_option: 0,
            explanation: "Prints 42.".to_string(),
        };
        verify_question(tmp.path(), &ok_out, "test").expect("valid output question passes");

        let wrong_out = QuizQuestion {
            kind: QuestionKind::Output {
                answer: "99\n".to_string(),
            },
            options: vec!["99".to_string(), "42".to_string()],
            ..ok_out.clone()
        };
        assert!(
            verify_question(tmp.path(), &wrong_out, "test").is_err(),
            "wrong output answer must fail"
        );

        let mismatched_option = QuizQuestion {
            options: vec!["99".to_string(), "42".to_string()],
            correct_option: 0,
            ..ok_out
        };
        assert!(
            verify_question(tmp.path(), &mismatched_option, "test").is_err(),
            "option/answer mismatch must fail"
        );

        let ok_err = QuizQuestion {
            id: "q2".to_string(),
            prompt: "Does this compile?".to_string(),
            snippet: "q_err.rs".to_string(),
            kind: QuestionKind::Compile {
                compiles: false,
                error_code: Some("E0423".to_string()),
                answer: None,
            },
            options: vec!["Yes".to_string(), "No — E0423 (missing `!`)".to_string()],
            correct_option: 1,
            explanation: "Macros need `!`.".to_string(),
        };
        verify_question(tmp.path(), &ok_err, "test").expect("valid compile-fail question passes");

        let wrong_err_code = QuizQuestion {
            kind: QuestionKind::Compile {
                compiles: false,
                error_code: Some("E0384".to_string()),
                answer: None,
            },
            options: vec!["Yes".to_string(), "No — E0384".to_string()],
            ..ok_err
        };
        assert!(
            verify_question(tmp.path(), &wrong_err_code, "test").is_err(),
            "wrong compile error code must fail"
        );

        let ok_panic = QuizQuestion {
            id: "q3".to_string(),
            prompt: "Does this panic?".to_string(),
            snippet: "q_panic.rs".to_string(),
            kind: QuestionKind::Panic {
                panics: true,
                panic_contains: Some("boom".to_string()),
            },
            options: vec!["Yes".to_string(), "No".to_string()],
            correct_option: 0,
            explanation: "Calls panic!.".to_string(),
        };
        verify_question(tmp.path(), &ok_panic, "test").expect("valid panic question passes");

        let wrong_panic = QuizQuestion {
            kind: QuestionKind::Panic {
                panics: false,
                panic_contains: None,
            },
            ..ok_panic
        };
        assert!(
            verify_question(tmp.path(), &wrong_panic, "test").is_err(),
            "false negative panic key must fail"
        );
    }
}
