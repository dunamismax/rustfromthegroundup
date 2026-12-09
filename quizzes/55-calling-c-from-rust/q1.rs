use std::ffi::CString;

fn main() {
    match CString::new("abc\0def") {
        Ok(_) => println!("ok = true, nul_pos = 0"),
        Err(err) => println!("ok = false, nul_pos = {}", err.nul_position()),
    }
}
