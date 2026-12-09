use std::ffi::CString;

fn main() {
    let s = CString::new("rust").expect("no interior NUL");
    println!(
        "with_nul = {}, bytes = {}",
        s.as_bytes_with_nul().len(),
        s.as_bytes().len()
    );
}
