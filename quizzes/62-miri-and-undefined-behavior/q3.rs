fn checked_sub(slice: &[i32], start: usize, len: usize) -> Option<&[i32]> {
    let end = start.checked_add(len)?;
    slice.get(start..end)
}

fn main() {
    let safe_sub = checked_sub(&[1, 2, 3], usize::MAX, 1);
    println!("safe_sub = {safe_sub:?}");
}
