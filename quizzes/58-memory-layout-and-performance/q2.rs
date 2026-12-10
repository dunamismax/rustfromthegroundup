use std::mem::size_of;
use std::num::NonZeroU32;

fn main() {
    println!(
        "bool = {}, nz = {}",
        size_of::<Option<bool>>(),
        size_of::<Option<NonZeroU32>>()
    );
}
