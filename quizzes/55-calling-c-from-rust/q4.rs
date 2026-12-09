use std::ffi::CStr;

fn main() {
    let raw = b"hi\0extra\0";
    let cstr = CStr::from_bytes_until_nul(raw).expect("has NUL");
    println!("text = {}", cstr.to_str().expect("valid UTF-8"));
}
