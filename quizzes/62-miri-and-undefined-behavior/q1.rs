use std::mem::MaybeUninit;

fn main() {
    let mut slot = MaybeUninit::<i32>::uninit();
    slot.write(42);
    // SAFETY: `slot.write(42)` just initialized the value.
    let ready = unsafe { slot.assume_init() };
    println!("ready = {ready}");
}
