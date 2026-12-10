use std::ffi::CString;

fn main() {
    let raw = CString::new("rust").expect("no NUL").into_raw();
    // SAFETY: `raw` came directly from `CString::into_raw` and is reclaimed once.
    let owned = unsafe { CString::from_raw(raw) };
    println!("reclaimed = {}", owned.to_str().expect("valid UTF-8"));
}
