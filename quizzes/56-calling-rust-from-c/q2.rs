use std::panic::catch_unwind;

fn guarded_ffi(should_fail: bool) -> i32 {
    let res = catch_unwind(|| {
        if should_fail {
            panic!("boom");
        }
        0
    });
    res.unwrap_or(-3)
}

fn main() {
    println!("status = {}", guarded_ffi(true));
}
