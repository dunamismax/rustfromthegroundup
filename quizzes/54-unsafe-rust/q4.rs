fn main() {
    let mut score = 40;
    let p: *mut i32 = &raw mut score;
    // SAFETY: `p` points to the live, aligned, initialized local `score` and
    // no other pointer or reference aliases it during this update.
    unsafe {
        *p += 5;
    }
    println!("score = {score}");
}
