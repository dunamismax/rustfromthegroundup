//! # Exercise 2: Sound Disjoint Mutable References
//!
//! Implement `get_two_mut<T>(slice: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)>`.
//! Return `None` if `i == j` (to prevent aliasing `&mut T` undefined behavior!)
//! or if either index is out of bounds. Otherwise return `Some((&mut slice[i], &mut slice[j]))`
//! derived soundly from a single base `as_mut_ptr()`.

#[must_use]
pub fn get_two_mut<T>(slice: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)> {
    if i == j || i >= slice.len() || j >= slice.len() {
        return None;
    }

    let base: *mut T = slice.as_mut_ptr();

    // SAFETY:
    // - Both `i < slice.len()` and `j < slice.len()` were checked above, so
    //   `base.add(i)` and `base.add(j)` are valid, aligned, and initialized.
    // - `i != j` guarantees the two pointers do not alias, and both share the
    //   single root provenance of `base`.
    // - The returned references tie their lifetime to `slice`, keeping `slice`
    //   exclusively borrowed while either reference is live.
    unsafe { Some((&mut *base.add(i), &mut *base.add(j))) }
}
