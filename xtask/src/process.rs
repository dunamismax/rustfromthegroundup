//! Cross-platform process execution with timeout, output byte caps, stdin
//! piping, and RAII temporary directories.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct RunSpec<'a> {
    pub program: &'a Path,
    pub args: &'a [String],
    pub cwd: Option<&'a Path>,
    pub stdin: &'a [u8],
    pub timeout: Duration,
    pub max_output_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct RunOutcome {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub output_exceeded: bool,
}

pub fn run_capped(spec: &RunSpec<'_>) -> Result<RunOutcome, String> {
    let mut cmd = Command::new(spec.program);
    cmd.args(spec.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = spec.cwd {
        cmd.current_dir(dir);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed to spawn '{}': {e}", spec.program.display()))?;

    let mut stdin_pipe = child
        .stdin
        .take()
        .ok_or_else(|| "failed to capture child stdin".to_string())?;
    let stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| "failed to capture child stdout".to_string())?;
    let stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| "failed to capture child stderr".to_string())?;

    let stdin_data = spec.stdin.to_vec();
    let stdin_handle = thread::spawn(move || {
        // Ignore BrokenPipe: a process may exit before consuming all stdin.
        let _ = stdin_pipe.write_all(&stdin_data);
        drop(stdin_pipe);
    });

    let exceeded = Arc::new(AtomicBool::new(false));
    let cap = spec.max_output_bytes;

    let stdout_exceeded = Arc::clone(&exceeded);
    let stdout_handle = thread::spawn(move || read_capped(stdout_pipe, cap, &stdout_exceeded));

    let stderr_exceeded = Arc::clone(&exceeded);
    let stderr_handle = thread::spawn(move || read_capped(stderr_pipe, cap, &stderr_exceeded));

    let deadline = Instant::now() + spec.timeout;
    let mut timed_out = false;
    let mut output_exceeded = false;
    let status = loop {
        if exceeded.load(Ordering::Relaxed) {
            output_exceeded = true;
            let _ = child.kill();
            break child.wait().ok();
        }
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    let _ = child.kill();
                    break child.wait().ok();
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                let _ = child.kill();
                return Err(format!("failed waiting on child process: {e}"));
            }
        }
    };

    let _ = stdin_handle.join();
    let stdout_bytes = stdout_handle
        .join()
        .map_err(|_| "stdout reader thread panicked".to_string())?;
    let stderr_bytes = stderr_handle
        .join()
        .map_err(|_| "stderr reader thread panicked".to_string())?;

    if exceeded.load(Ordering::Relaxed) {
        output_exceeded = true;
    }

    Ok(RunOutcome {
        exit_code: status.and_then(|s| s.code()),
        stdout: normalize_newlines(&String::from_utf8_lossy(&stdout_bytes)),
        stderr: normalize_newlines(&String::from_utf8_lossy(&stderr_bytes)),
        timed_out,
        output_exceeded,
    })
}

fn read_capped<R: Read>(mut reader: R, cap: usize, exceeded: &AtomicBool) -> Vec<u8> {
    let mut out = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        match reader.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if out.len().saturating_add(n) > cap {
                    let take = cap.saturating_sub(out.len());
                    out.extend_from_slice(&chunk[..take]);
                    exceeded.store(true, Ordering::Relaxed);
                    break;
                }
                out.extend_from_slice(&chunk[..n]);
            }
        }
    }
    out
}

pub fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n")
}

/// Runs a build/tool command, streaming its output on failure.
pub fn run_status(program: &str, args: &[&str], cwd: &Path) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .status()
        .map_err(|e| format!("failed to run `{program} {}`: {e}", args.join(" ")))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "command failed (exit {:?}): `{program} {}`",
            status.code(),
            args.join(" ")
        ))
    }
}

pub fn run_capture(
    program: &str,
    args: &[&str],
    cwd: &Path,
) -> Result<std::process::Output, String> {
    Command::new(program)
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| format!("failed to run `{program} {}`: {e}", args.join(" ")))
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// RAII temporary directory deleted automatically on drop.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new(prefix: &str) -> Result<Self, String> {
        let pid = std::process::id();
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rftgu-{prefix}-{pid}-{seq}"));
        if dir.exists() {
            fs::remove_dir_all(&dir)
                .map_err(|e| format!("failed to clear existing temp dir {}: {e}", dir.display()))?;
        }
        fs::create_dir_all(&dir)
            .map_err(|e| format!("failed to create temp dir {}: {e}", dir.display()))?;
        Ok(Self { path: dir })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("failed to create dir {}: {e}", dst.display()))?;
    let entries =
        fs::read_dir(src).map_err(|e| format!("failed to read dir {}: {e}", src.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to read dir entry: {e}"))?;
        let name = entry.file_name();
        if name == "target" {
            continue;
        }
        let from = entry.path();
        let to = dst.join(&name);
        let ty = entry
            .file_type()
            .map_err(|e| format!("failed to stat {}: {e}", from.display()))?;
        if ty.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            fs::copy(&from, &to).map_err(|e| {
                format!("failed to copy {} to {}: {e}", from.display(), to.display())
            })?;
        }
    }
    Ok(())
}
