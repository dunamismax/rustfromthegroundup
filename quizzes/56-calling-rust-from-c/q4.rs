#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_value(out: *mut i32, value: i32) {
    if !out.is_null() {
        // SAFETY: Caller guarantees `out` is valid and aligned when non-null.
        unsafe {
            *out = value;
        }
    }
}

fn main() {
    let mut x = 0;
    write_value(&raw mut x, 9);
    println!("written = {x}");
}
