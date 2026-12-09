fn main() {
    println!("cargo::rerun-if-changed=c_src/clamp.c");

    let mut build = cc::Build::new();
    build.file("c_src/clamp.c").warnings(true);
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && std::env::var_os("AR").is_none()
        && std::path::Path::new("/usr/bin/ar").is_file()
    {
        build.archiver("/usr/bin/ar");
    }
    build.compile("ex55_clamp");
}
