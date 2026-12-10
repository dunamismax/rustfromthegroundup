//! Integration test for Lesson 56: compiles `src/lib.rs` into a real Rust
//! `staticlib`, compiles and links `c_host/main.c` against it using the
//! platform's native C compiler (GCC, Clang, or Windows MSVC `cl.exe`), and
//! runs the resulting C executable.

#![cfg(not(miri))]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = env::temp_dir().join(format!("{prefix}-{}-{id}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir for C host integration test");
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn rustc_host_triple() -> String {
    let out = Command::new("rustc")
        .arg("-vV")
        .output()
        .expect("run `rustc -vV`");
    assert!(
        out.status.success(),
        "`rustc -vV` failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(str::trim)
        .expect("`rustc -vV` output should include `host: <triple>`")
        .to_string()
}

fn parse_native_static_libs(stderr: &str) -> Vec<String> {
    let Some(line) = stderr.lines().find(|l| l.contains("native-static-libs:")) else {
        return Vec::new();
    };
    let (_, rest) = line
        .split_once("native-static-libs:")
        .expect("checked prefix");
    rest.split_whitespace().map(str::to_string).collect()
}

#[test]
fn c_program_links_rust_staticlib_and_runs_end_to_end() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lib_rs = manifest_dir.join("src/lib.rs");
    let include_dir = manifest_dir.join("include");
    let c_main = manifest_dir.join("c_host/main.c");

    let tmp = TempDir::new("l56-c-host");
    let host = rustc_host_triple();

    // 1. Build a real Rust `staticlib` and ask rustc which platform system
    //    libraries C linkers must append when linking it.
    let staticlib_name = if cfg!(target_env = "msvc") {
        "l56_calling_rust_from_c.lib"
    } else {
        "libl56_calling_rust_from_c.a"
    };
    let staticlib_path = tmp.path().join(staticlib_name);

    let rustc_out = Command::new("rustc")
        .args([
            "--edition",
            "2024",
            "--crate-type",
            "staticlib",
            "--crate-name",
            "l56_calling_rust_from_c",
            "--print",
            "native-static-libs",
            "-o",
        ])
        .arg(&staticlib_path)
        .arg(&lib_rs)
        .output()
        .expect("invoke rustc to build staticlib");

    assert!(
        rustc_out.status.success(),
        "rustc failed to build staticlib:\n{}",
        String::from_utf8_lossy(&rustc_out.stderr)
    );
    assert!(
        staticlib_path.is_file(),
        "expected staticlib at {}",
        staticlib_path.display()
    );

    let native_libs = parse_native_static_libs(&String::from_utf8_lossy(&rustc_out.stderr));

    // 2. Discover the native C compiler (GCC, Clang, or Windows MSVC cl.exe)
    //    via `cc::Build` so MSVC INCLUDE/LIB/PATH variables are set up cleanly.
    let compiler = cc::Build::new()
        .target(&host)
        .host(&host)
        .opt_level(0)
        .get_compiler();

    let exe_path = tmp
        .path()
        .join(format!("c_host{}", std::env::consts::EXE_SUFFIX));

    let mut cmd = compiler.to_command();
    cmd.current_dir(tmp.path());

    if compiler.is_like_msvc() {
        cmd.arg("/nologo")
            .arg("/MD")
            .arg("/W3")
            .arg("/I")
            .arg(&include_dir)
            .arg(&c_main)
            .arg(&staticlib_path)
            .arg(format!("/Fe:{}", exe_path.display()))
            .arg("/link");
        for lib in &native_libs {
            cmd.arg(lib);
        }
    } else {
        cmd.arg("-Wall")
            .arg("-Wextra")
            .arg("-I")
            .arg(&include_dir)
            .arg(&c_main)
            .arg(&staticlib_path)
            .arg("-o")
            .arg(&exe_path);
        for lib in &native_libs {
            cmd.arg(lib);
        }
    }

    let cc_out = cmd
        .output()
        .expect("invoke native C compiler to link c_host");
    assert!(
        cc_out.status.success(),
        "C compiler failed to compile and link c_host/main.c:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&cc_out.stdout),
        String::from_utf8_lossy(&cc_out.stderr)
    );

    // 3. Execute the compiled C binary and verify every Rust FFI call.
    let run_out = Command::new(&exe_path)
        .output()
        .expect("run linked C host binary");
    assert!(
        run_out.status.success(),
        "linked C host exited with {:?}:\nstdout:\n{}\nstderr:\n{}",
        run_out.status.code(),
        String::from_utf8_lossy(&run_out.stdout),
        String::from_utf8_lossy(&run_out.stderr)
    );

    let stdout = String::from_utf8_lossy(&run_out.stdout);
    assert!(
        stdout.contains("C called rust_add_checked(19, 23): rc=0 sum=42"),
        "unexpected stdout:\n{stdout}"
    );
    assert!(
        stdout.contains("C called rust_add_checked(MAX, 1): rc=-2"),
        "unexpected stdout:\n{stdout}"
    );
    assert!(
        stdout.contains("C called rust_text_metrics: bytes=26 words=5 lines=2"),
        "unexpected stdout:\n{stdout}"
    );
    assert!(
        stdout.contains("C received Rust badge: [L7] Ada"),
        "unexpected stdout:\n{stdout}"
    );
}
