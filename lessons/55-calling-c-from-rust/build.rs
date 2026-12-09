//! Build script for Lesson 55: compiles `c_src/stats.c` into a static library
//! (`c_stats`) and tells Cargo to link it into our Rust binary.

fn main() {
    // Tell Cargo to re-run this build script whenever the C header or source
    // file changes.
    println!("cargo::rerun-if-changed=c_src/stats.h");
    println!("cargo::rerun-if-changed=c_src/stats.c");

    // The `cc` crate (https://docs.rs/cc) finds the platform's native C
    // compiler (`gcc`, `clang`, or MSVC `cl.exe`), compiles our C file with
    // the right target flags, archives it into a static library, and emits the
    // linker flags Cargo needs automatically.
    let mut build = cc::Build::new();
    build.file("c_src/stats.c").include("c_src").warnings(true);

    // On macOS, Apple's linker requires 8-byte-aligned Mach-O archive members.
    // Prefer `/usr/bin/ar` if the user has GNU binutils earlier in `PATH` and
    // has not explicitly set `AR`.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && std::env::var_os("AR").is_none()
        && std::path::Path::new("/usr/bin/ar").is_file()
    {
        build.archiver("/usr/bin/ar");
    }

    build.compile("c_stats");
}
