use std::ptr;

fn main() {
    let mut nums = [1, 2, 3];
    let base = nums.as_mut_ptr();
    // SAFETY: 0 and 2 are both in bounds of the 3-element array and share base provenance.
    unsafe {
        ptr::swap(base, base.add(2));
    }
    println!("nums = {nums:?}");
}
